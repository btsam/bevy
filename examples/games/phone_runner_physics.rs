//! Phone Runner with Rapier Physics Integration
//! 完整物理引擎集成版本

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

use bevy::{prelude::*, window::PresentMode};
use bevy_rapier3d::prelude::*;

// ============================================================================
// 游戏配置
// ============================================================================

const PHONE_SIZE: Vec3 = Vec3::new(0.7, 1.5, 0.1);
const SCROLL_SPEED: f32 = 5.0;
const PARTICLE_COUNT: usize = 30;

// ============================================================================
// 组件
// ============================================================================

#[derive(Component)]
struct Phone {
    model_id: u32,
}

#[derive(Component)]
struct Obstacle {
    speed: f32,
}

#[derive(Component)]
struct Particle {
    lifetime: Timer,
}

#[derive(Component)]
struct Background;

#[derive(Component)]
struct DynamicCamera {
    shake: f32,
    target_position: Vec3,
}

// ============================================================================
// 资源
// ============================================================================

#[derive(Resource)]
struct PhoneModels {
    current: usize,
    count: usize,
}

#[derive(Resource)]
struct GameMusic {
    intensity: f32,
}

#[derive(Resource)]
struct SpawnTimer(Timer);

// ============================================================================
// 主程序
// ============================================================================

fn main() {
    let mut app = App::new();

    app.add_plugins((
        DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Phone Runner".into(),
                resolution: (1920., 1080.).into(),
                present_mode: PresentMode::Mailbox,
                ..default()
            }),
            ..default()
        }),
        RapierPhysicsPlugin::<NoUserData>::default(),
        // RapierDebugRenderPlugin::default(), // 调试可视化
    ))
    .insert_resource(PhoneModels {
        current: 0,
        count: 300,
    })
    .insert_resource(GameMusic { intensity: 0.5 })
    .insert_resource(SpawnTimer(Timer::from_seconds(
        2.0,
        TimerMode::Repeating,
    )))
    .add_systems(Startup, setup)
    .add_systems(
        Update,
        (
            control_phone,
            switch_phone_model,
            scroll_obstacles,
            spawn_obstacles,
            update_particles,
            camera_follow,
            handle_collisions,
            update_music,
        ),
    )
    .run();
}

// ============================================================================
// 系统实现
// ============================================================================

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // 相机
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0., 10., 20.).looking_at(Vec3::new(0., 1., 0.), Vec3::Y),
        DynamicCamera {
            shake: 0.,
            target_position: Vec3::new(0., 10., 20.),
        },
    ));

    // 光源
    commands.spawn((
        PointLight {
            intensity: 5_000_000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(5., 10., 5.),
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: 10000.,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.5, 0.5, 0.)),
    ));

    // 手机（主角）
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::from_size(PHONE_SIZE))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.2, 0.6, 0.9),
            metallic: 0.9,
            perceptual_roughness: 0.1,
            ..default()
        })),
        Transform::from_xyz(0., 1.5, 0.),
        Phone { model_id: 0 },
        // Rapier 物理组件
        RigidBody::Dynamic,
        Collider::cuboid(PHONE_SIZE.x / 2., PHONE_SIZE.y / 2., PHONE_SIZE.z / 2.),
        Velocity::default(),
        GravityScale(0.0), // 禁用重力，手动控制
        Damping {
            linear_damping: 2.0,
            angular_damping: 5.0,
        },
        ActiveEvents::COLLISION_EVENTS,
    ));

    // 地面
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(100., 100.))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.3, 0.3, 0.4),
            perceptual_roughness: 0.8,
            ..default()
        })),
        Transform::from_xyz(0., 0., 0.),
        Background,
        RigidBody::Fixed,
        Collider::cuboid(50., 0.1, 50.),
    ));
}

/// 手机控制系统
fn control_phone(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Velocity, With<Phone>>,
    time: Res<Time>,
) {
    if let Ok(mut velocity) = query.get_single_mut() {
        let mut direction = Vec3::ZERO;

        if keyboard.pressed(KeyCode::ArrowLeft) {
            direction.x -= 1.;
        }
        if keyboard.pressed(KeyCode::ArrowRight) {
            direction.x += 1.;
        }
        if keyboard.pressed(KeyCode::ArrowUp) {
            direction.y += 1.;
        }
        if keyboard.pressed(KeyCode::ArrowDown) {
            direction.y -= 1.;
        }

        let speed = 10.0;
        velocity.linvel = direction.normalize_or_zero() * speed;
    }
}

/// 切换手机型号
fn switch_phone_model(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut models: ResMut<PhoneModels>,
    mut query: Query<(&mut Phone, &mut MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if keyboard.just_pressed(KeyCode::Space) {
        models.current = (models.current + 1) % models.count;

        if let Ok((mut phone, mut material)) = query.get_single_mut() {
            phone.model_id = models.current as u32;

            // 根据型号变换颜色
            let hue = (models.current as f32 * 1.2) % 360.0;
            *material = MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::hsl(hue, 0.8, 0.6),
                metallic: 0.9,
                perceptual_roughness: 0.1,
                ..default()
            }));

            #[cfg(target_arch = "wasm32")]
            web_sys::console::log_1(&format!("切换到手机型号: {}", models.current).into());
        }
    }
}

/// 生成障碍物
fn spawn_obstacles(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut timer: ResMut<SpawnTimer>,
    time: Res<Time>,
) {
    if timer.0.tick(time.delta()).just_finished() {
        let x = (time.elapsed_secs() * 3.5).sin() * 8.0;
        let y = 1.0 + (time.elapsed_secs() * 2.1).cos().abs() * 2.0;

        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(1., 1., 1.))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0.9, 0.3, 0.3),
                metallic: 0.5,
                ..default()
            })),
            Transform::from_xyz(x, y, -30.),
            Obstacle { speed: SCROLL_SPEED },
            RigidBody::KinematicVelocityBased,
            Collider::cuboid(0.5, 0.5, 0.5),
            ActiveEvents::COLLISION_EVENTS,
        ));
    }
}

/// 滚动障碍物
fn scroll_obstacles(
    mut commands: Commands,
    mut query: Query<(Entity, &mut Transform, &Obstacle)>,
    time: Res<Time>,
) {
    for (entity, mut transform, obstacle) in query.iter_mut() {
        transform.translation.z += obstacle.speed * time.delta_secs();

        // 超出屏幕则删除
        if transform.translation.z > 20. {
            commands.entity(entity).despawn();
        }
    }
}

/// 碰撞处理
fn handle_collisions(
    mut commands: Commands,
    mut collision_events: EventReader<CollisionEvent>,
    obstacles: Query<Entity, With<Obstacle>>,
    mut camera: Query<&mut DynamicCamera>,
    mut music: ResMut<GameMusic>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    transforms: Query<&Transform>,
) {
    for event in collision_events.read() {
        if let CollisionEvent::Started(e1, e2, _) = event {
            // 检查是否是手机和障碍物碰撞
            let obstacle_entity = if obstacles.contains(*e1) {
                Some(*e1)
            } else if obstacles.contains(*e2) {
                Some(*e2)
            } else {
                None
            };

            if let Some(obstacle) = obstacle_entity {
                // 获取碰撞位置
                if let Ok(transform) = transforms.get(obstacle) {
                    let pos = transform.translation;

                    // 生成粒子
                    spawn_particles(&mut commands, &mut meshes, &mut materials, pos);

                    // 相机震动
                    if let Ok(mut cam) = camera.get_single_mut() {
                        cam.shake = 0.5;
                    }

                    // 音乐增强
                    music.intensity = (music.intensity + 0.3).min(1.0);

                    // 销毁障碍物
                    commands.entity(obstacle).despawn();

                    // JavaScript 音效触发
                    #[cfg(target_arch = "wasm32")]
                    {
                        if let Some(window) = web_sys::window() {
                            if let Ok(audio) = js_sys::Reflect::get(
                                &window,
                                &"audioEngine".into(),
                            ) {
                                let _ = js_sys::Reflect::apply(
                                    &js_sys::Reflect::get(
                                        &audio,
                                        &"playCollisionSound".into(),
                                    )
                                    .unwrap()
                                    .into(),
                                    &audio,
                                    &js_sys::Array::new(),
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

/// 生成粒子效果
fn spawn_particles(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    position: Vec3,
) {
    for i in 0..PARTICLE_COUNT {
        let angle = (i as f32 / PARTICLE_COUNT as f32) * std::f32::consts::TAU;
        let velocity = Vec3::new(angle.cos(), 1.0, angle.sin()) * 3.0;

        commands.spawn((
            Mesh3d(meshes.add(Sphere::new(0.1))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0.9, 0.5, 0.2),
                emissive: LinearRgba::rgb(5.0, 2.0, 0.5),
                ..default()
            })),
            Transform::from_translation(position),
            Particle {
                lifetime: Timer::from_seconds(2.0, TimerMode::Once),
            },
            RigidBody::Dynamic,
            Collider::ball(0.1),
            Velocity::linear(velocity),
            GravityScale(1.0),
        ));
    }
}

/// 更新粒子
fn update_particles(
    mut commands: Commands,
    mut query: Query<(Entity, &mut Particle, &mut Transform)>,
    time: Res<Time>,
) {
    for (entity, mut particle, mut transform) in query.iter_mut() {
        particle.lifetime.tick(time.delta());

        if particle.lifetime.finished() {
            commands.entity(entity).despawn();
        } else {
            // 渐隐效果
            let remaining = particle.lifetime.fraction_remaining();
            transform.scale = Vec3::splat(remaining);
        }
    }
}

/// 相机跟随
fn camera_follow(
    mut camera: Query<(&mut Transform, &mut DynamicCamera), Without<Phone>>,
    phone: Query<&Transform, With<Phone>>,
    time: Res<Time>,
) {
    if let Ok((mut cam_transform, mut cam)) = camera.get_single_mut() {
        if let Ok(phone_transform) = phone.get_single() {
            // 跟随手机
            cam.target_position = phone_transform.translation + Vec3::new(0., 10., 20.);

            // 平滑移动
            cam_transform.translation = cam_transform
                .translation
                .lerp(cam.target_position, time.delta_secs() * 2.0);

            // 震动效果
            if cam.shake > 0.0 {
                let shake_offset = Vec3::new(
                    (time.elapsed_secs() * 50.).sin() * cam.shake,
                    (time.elapsed_secs() * 43.).cos() * cam.shake,
                    0.,
                );
                cam_transform.translation += shake_offset;
                cam.shake *= 0.9; // 衰减
            }

            // 看向手机
            cam_transform.look_at(phone_transform.translation, Vec3::Y);
        }
    }
}

/// 更新动态音乐
fn update_music(mut music: ResMut<GameMusic>, time: Res<Time>) {
    // 强度逐渐回落
    music.intensity = (music.intensity - time.delta_secs() * 0.2).max(0.3);

    // 通过 JavaScript 更新音频
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window() {
            if let Ok(audio) = js_sys::Reflect::get(&window, &"audioEngine".into()) {
                let _ = js_sys::Reflect::apply(
                    &js_sys::Reflect::get(&audio, &"updateIntensity".into())
                        .unwrap()
                        .into(),
                    &audio,
                    &js_sys::Array::of1(&music.intensity.into()),
                );
            }
        }
    }
}
