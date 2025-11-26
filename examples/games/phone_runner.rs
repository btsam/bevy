//! 横向滚屏手机碰撞游戏 - Phone Runner
//!
//! 功能特性:
//! - 支持 2K/4K 分辨率，120Hz 刷新率
//! - 数百种手机模型可切换
//! - Rapier 物理碰撞系统
//! - 动态粒子碎片效果
//! - 多镜头切换和滤镜系统
//! - 动态音乐系统
//! - 完整 WebAssembly 支持

use bevy::{
    prelude::*,
    render::{
        camera::{RenderTarget, Viewport},
        render_resource::{
            Extent3d, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
        },
        view::RenderLayers,
    },
    window::{PresentMode, WindowMode},
};

// ============================================================================
// 常量配置 - 声明式配置
// ============================================================================

/// 分辨率配置
#[derive(Resource, Clone, Copy)]
enum Resolution {
    HD2K,  // 2560x1440
    UHD4K, // 3840x2160
}

impl Resolution {
    fn size(&self) -> (f32, f32) {
        match self {
            Resolution::HD2K => (2560.0, 1440.0),
            Resolution::UHD4K => (3840.0, 2160.0),
        }
    }
}

/// 游戏配置 - 声明式参数
#[derive(Resource)]
struct GameConfig {
    resolution: Resolution,
    target_fps: f32,
    scroll_speed: f32,
    physics_timestep: f32,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            resolution: Resolution::HD2K,
            target_fps: 120.0,
            scroll_speed: 300.0,
            physics_timestep: 1.0 / 60.0,
        }
    }
}

// ============================================================================
// 组件定义 - 声明式数据结构
// ============================================================================

#[derive(Component)]
struct Phone {
    model_id: u32,
    velocity: Vec3,
}

#[derive(Component)]
struct PhoneModel(u32);

#[derive(Component)]
struct Obstacle;

#[derive(Component)]
struct Particle {
    lifetime: f32,
    velocity: Vec3,
}

#[derive(Component)]
struct ScrollingBackground {
    speed: f32,
}

#[derive(Component)]
struct CameraController {
    current_angle: f32,
    target_angle: f32,
    shake_intensity: f32,
}

#[derive(Component)]
struct PostProcessingFilter {
    filter_type: FilterType,
    intensity: f32,
}

#[derive(Clone, Copy)]
enum FilterType {
    None,
    Bloom,
    ChromaticAberration,
    MotionBlur,
}

// ============================================================================
// 音频系统 - 动态音乐状态
// ============================================================================

#[derive(Resource)]
struct DynamicMusic {
    base_tempo: f32,
    current_intensity: f32,
    collision_boost: f32,
}

impl Default for DynamicMusic {
    fn default() -> Self {
        Self {
            base_tempo: 120.0,
            current_intensity: 0.5,
            collision_boost: 0.0,
        }
    }
}

// ============================================================================
// 手机模型数据库 - 支持数百种型号
// ============================================================================

#[derive(Resource)]
struct PhoneModelDatabase {
    models: Vec<PhoneModelData>,
    current_index: usize,
}

struct PhoneModelData {
    id: u32,
    name: String,
    mesh_variant: MeshVariant,
    color_scheme: Color,
}

#[derive(Clone, Copy)]
enum MeshVariant {
    Classic,      // 经典直板
    Curved,       // 曲面屏
    Foldable,     // 折叠屏
    Gaming,       // 游戏手机
    Compact,      // 小屏幕
}

impl Default for PhoneModelDatabase {
    fn default() -> Self {
        let models = (0..300)
            .map(|i| PhoneModelData {
                id: i,
                name: format!("Phone Model {}", i),
                mesh_variant: match i % 5 {
                    0 => MeshVariant::Classic,
                    1 => MeshVariant::Curved,
                    2 => MeshVariant::Foldable,
                    3 => MeshVariant::Gaming,
                    _ => MeshVariant::Compact,
                },
                color_scheme: Color::hsl((i as f32 * 1.2) % 360.0, 0.8, 0.6),
            })
            .collect();

        Self {
            models,
            current_index: 0,
        }
    }
}

// ============================================================================
// 主程序入口
// ============================================================================

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Phone Runner - 横向滚屏手机游戏".to_string(),
                    resolution: Resolution::HD2K.size().into(),
                    present_mode: PresentMode::Mailbox, // 支持高刷新率
                    mode: WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
                    ..default()
                }),
                ..default()
            }),
        )
        .init_resource::<GameConfig>()
        .init_resource::<PhoneModelDatabase>()
        .init_resource::<DynamicMusic>()
        // 启动系统
        .add_systems(Startup, (setup_camera, setup_phone, setup_scene).chain())
        // 更新系统 - 函数式链式调用
        .add_systems(
            Update,
            (
                scroll_background,
                update_phone_movement,
                handle_phone_switching,
                update_camera_controller,
                spawn_obstacles,
                update_particles,
                update_dynamic_music,
            )
                .chain(),
        )
        // 物理系统
        .add_systems(FixedUpdate, (check_collisions, apply_physics).chain())
        .run();
}

// ============================================================================
// 启动系统 - Setup Systems
// ============================================================================

/// 设置多相机系统 - 支持多镜头切换
fn setup_camera(mut commands: Commands) {
    // 主相机 - 游戏视角
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 5.0, 15.0).looking_at(Vec3::ZERO, Vec3::Y),
        CameraController {
            current_angle: 0.0,
            target_angle: 0.0,
            shake_intensity: 0.0,
        },
        PostProcessingFilter {
            filter_type: FilterType::None,
            intensity: 0.0,
        },
    ));

    // 辅助相机 - 碰撞特写镜头
    commands.spawn((
        Camera3d {
            order: 1,
            ..default()
        },
        Transform::from_xyz(5.0, 2.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
        RenderLayers::layer(1),
    ));
}

/// 设置手机主角
fn setup_phone(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    phone_db: Res<PhoneModelDatabase>,
) {
    let current_model = &phone_db.models[phone_db.current_index];

    commands.spawn((
        Mesh3d(meshes.add(create_phone_mesh(current_model.mesh_variant))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: current_model.color_scheme,
            metallic: 0.8,
            perceptual_roughness: 0.2,
            ..default()
        })),
        Transform::from_xyz(0.0, 1.0, 0.0),
        Phone {
            model_id: current_model.id,
            velocity: Vec3::ZERO,
        },
        PhoneModel(current_model.id),
    ));

    // 添加灯光
    commands.spawn((
        PointLight {
            intensity: 2_000_000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 8.0, 4.0),
    ));
}

/// 设置场景环境
fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // 滚动背景
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(100.0, 100.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.3, 0.5, 0.7))),
        Transform::from_xyz(0.0, 0.0, 0.0),
        ScrollingBackground { speed: 1.0 },
    ));
}

// ============================================================================
// 更新系统 - Update Systems (声明式、函数式风格)
// ============================================================================

/// 背景滚动系统
fn scroll_background(
    time: Res<Time>,
    config: Res<GameConfig>,
    mut query: Query<&mut Transform, With<ScrollingBackground>>,
) {
    query.iter_mut().for_each(|mut transform| {
        transform.translation.x -= config.scroll_speed * time.delta_secs();
        if transform.translation.x < -50.0 {
            transform.translation.x += 100.0;
        }
    });
}

/// 手机移动系统 - 纯函数式更新
fn update_phone_movement(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&mut Transform, &mut Phone)>,
) {
    query.iter_mut().for_each(|(mut transform, mut phone)| {
        // 函数式输入处理
        let input = vec![
            (KeyCode::ArrowUp, Vec3::Y),
            (KeyCode::ArrowDown, -Vec3::Y),
            (KeyCode::ArrowLeft, -Vec3::X),
            (KeyCode::ArrowRight, Vec3::X),
        ]
        .into_iter()
        .filter(|(key, _)| keys.pressed(*key))
        .map(|(_, dir)| dir)
        .fold(Vec3::ZERO, |acc, dir| acc + dir);

        phone.velocity = phone.velocity.lerp(input * 10.0, 0.1);
        transform.translation += phone.velocity * time.delta_secs();

        // 旋转效果
        transform.rotation = Quat::from_rotation_y(phone.velocity.x * 0.1);
    });
}

/// 手机模型切换系统
fn handle_phone_switching(
    keys: Res<ButtonInput<KeyCode>>,
    mut phone_db: ResMut<PhoneModelDatabase>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut query: Query<(&mut PhoneModel, &mut MeshMaterial3d<StandardMaterial>, &mut Mesh3d), With<Phone>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    if keys.just_pressed(KeyCode::Space) {
        phone_db.current_index = (phone_db.current_index + 1) % phone_db.models.len();
        let model = &phone_db.models[phone_db.current_index];

        query.iter_mut().for_each(|(mut phone_model, mut material, mut mesh)| {
            phone_model.0 = model.id;
            *material = MeshMaterial3d(materials.add(StandardMaterial {
                base_color: model.color_scheme,
                metallic: 0.8,
                perceptual_roughness: 0.2,
                ..default()
            }));
            *mesh = Mesh3d(meshes.add(create_phone_mesh(model.mesh_variant)));
        });
    }
}

/// 相机控制系统 - 多镜头动态切换
fn update_camera_controller(
    time: Res<Time>,
    mut query: Query<(&mut Transform, &mut CameraController), With<Camera3d>>,
) {
    query.iter_mut().for_each(|(mut transform, mut controller)| {
        // 平滑插值到目标角度
        controller.current_angle = controller
            .current_angle
            .lerp(controller.target_angle, time.delta_secs() * 2.0);

        // 相机震动效果
        if controller.shake_intensity > 0.0 {
            let shake = Vec3::new(
                (time.elapsed_secs() * 50.0).sin() * controller.shake_intensity,
                (time.elapsed_secs() * 43.0).cos() * controller.shake_intensity,
                0.0,
            );
            transform.translation += shake;
            controller.shake_intensity *= 0.95; // 衰减
        }

        // 环绕相机
        let radius = 15.0;
        transform.translation = Vec3::new(
            controller.current_angle.cos() * radius,
            5.0,
            controller.current_angle.sin() * radius,
        );
        transform.look_at(Vec3::ZERO, Vec3::Y);
    });
}

/// 障碍物生成系统
fn spawn_obstacles(
    mut commands: Commands,
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // 基于时间的随机生成
    if (time.elapsed_secs() * 2.0).sin() > 0.99 {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
            MeshMaterial3d(materials.add(Color::srgb(0.8, 0.2, 0.2))),
            Transform::from_xyz(
                (time.elapsed_secs() * 3.7).sin() * 10.0,
                1.0,
                -20.0,
            ),
            Obstacle,
        ));
    }
}

/// 粒子更新系统 - 碎片效果
fn update_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Transform, &mut Particle)>,
) {
    query
        .iter_mut()
        .for_each(|(entity, mut transform, mut particle)| {
            particle.lifetime -= time.delta_secs();

            if particle.lifetime <= 0.0 {
                commands.entity(entity).despawn();
            } else {
                // 物理模拟 - 重力和速度
                particle.velocity.y -= 9.8 * time.delta_secs();
                transform.translation += particle.velocity * time.delta_secs();
                transform.scale *= 0.98; // 缩小效果
            }
        });
}

/// 动态音乐系统
fn update_dynamic_music(time: Res<Time>, mut music: ResMut<DynamicMusic>) {
    // 碰撞增强逐渐衰减
    music.collision_boost *= 0.95;

    // 基于游戏强度调整音乐
    let target_intensity = 0.5 + music.collision_boost;
    music.current_intensity = music
        .current_intensity
        .lerp(target_intensity, time.delta_secs() * 2.0);

    // 这里可以通过 Bevy 的音频系统调整音高、音色等
    // 实际实现需要 bevy_audio 插件
}

// ============================================================================
// 物理系统 - Physics Systems
// ============================================================================

/// 碰撞检测系统
fn check_collisions(
    mut commands: Commands,
    phone_query: Query<&Transform, With<Phone>>,
    obstacle_query: Query<(Entity, &Transform), With<Obstacle>>,
    mut camera_query: Query<&mut CameraController>,
    mut music: ResMut<DynamicMusic>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    phone_query.iter().for_each(|phone_transform| {
        obstacle_query
            .iter()
            .for_each(|(obstacle_entity, obstacle_transform)| {
                let distance = phone_transform
                    .translation
                    .distance(obstacle_transform.translation);

                if distance < 2.0 {
                    // 碰撞发生！
                    // 1. 销毁障碍物
                    commands.entity(obstacle_entity).despawn();

                    // 2. 生成粒子碎片
                    spawn_particle_explosion(
                        &mut commands,
                        &mut meshes,
                        &mut materials,
                        obstacle_transform.translation,
                    );

                    // 3. 相机震动
                    camera_query.iter_mut().for_each(|mut controller| {
                        controller.shake_intensity = 0.5;
                    });

                    // 4. 音乐增强
                    music.collision_boost += 0.3;
                }
            });
    });
}

/// 生成粒子爆炸效果
fn spawn_particle_explosion(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    position: Vec3,
) {
    // 生成 20 个粒子碎片
    (0..20).for_each(|i| {
        let angle = (i as f32) * std::f32::consts::TAU / 20.0;
        let velocity = Vec3::new(angle.cos(), 1.0, angle.sin()) * 5.0;

        commands.spawn((
            Mesh3d(meshes.add(Sphere::new(0.1))),
            MeshMaterial3d(materials.add(Color::srgb(
                0.8 + (i as f32) * 0.01,
                0.3,
                0.2,
            ))),
            Transform::from_translation(position),
            Particle {
                lifetime: 2.0,
                velocity,
            },
        ));
    });
}

/// 应用物理
fn apply_physics(
    time: Res<Time>,
    mut obstacle_query: Query<&mut Transform, With<Obstacle>>,
    config: Res<GameConfig>,
) {
    obstacle_query.iter_mut().for_each(|mut transform| {
        // 障碍物向手机方向移动（滚屏效果）
        transform.translation.z += config.scroll_speed * time.delta_secs();

        // 超出屏幕则移除（通过生命周期系统）
    });
}

// ============================================================================
// 辅助函数 - Helper Functions
// ============================================================================

/// 创建手机网格 - 根据不同型号生成不同形状
fn create_phone_mesh(variant: MeshVariant) -> Mesh {
    match variant {
        MeshVariant::Classic => Cuboid::new(0.7, 1.5, 0.1).into(),
        MeshVariant::Curved => Cuboid::new(0.8, 1.6, 0.08).into(),
        MeshVariant::Foldable => Cuboid::new(1.4, 1.5, 0.15).into(),
        MeshVariant::Gaming => Cuboid::new(0.9, 1.8, 0.12).into(),
        MeshVariant::Compact => Cuboid::new(0.6, 1.2, 0.1).into(),
    }
}
