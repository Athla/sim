use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};

const BALL_SIZE: f32 = 30.0;
const INITAL_VELOCITY: Vec2 = Vec2::new(200.0, 150.0);

#[derive(Component)]
struct Ball;

#[derive(Component)]
struct Velocity(Vec2);

#[derive(Resource)]
pub struct PhysicsSettings {
    velocity_mult: f32,
    gravity: f32,
}

impl Default for PhysicsSettings {
    fn default() -> Self {
        Self {
            velocity_mult: 0.8,
            gravity: -500.0,
        }
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(bevy_egui::EguiPlugin::default())
        .init_resource::<PhysicsSettings>()
        .add_systems(Startup, setup)
        .add_systems(EguiPrimaryContextPass, ui_system)
        .add_systems(Update, (apply_physics, bounce_ball, move_ball).chain())
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2d);

    commands.spawn((
        Ball,
        Velocity(INITAL_VELOCITY),
        Mesh2d(meshes.add(Circle::new(BALL_SIZE / 2.0))),
        MeshMaterial2d(materials.add(Color::srgb(1.0, 0.5, 0.5))),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
}

fn ui_system(
    mut contexts: EguiContexts,
    mut settings: ResMut<PhysicsSettings>,
    mut query: Query<(&mut Velocity, &mut Transform), With<Ball>>,
) {
    let ctx = match contexts.ctx_mut() {
        Ok(c) => c,
        Err(_) => return,
    };

    egui::Window::new("Physics Control").show(ctx, |ui| {
        ui.label("velocity mult: ");
        ui.add(egui::Slider::new(&mut settings.velocity_mult, -50.0..=50.0));

        ui.label("gravity: ");
        ui.add(egui::Slider::new(&mut settings.gravity, -800.0..=1500.0));

        if ui.button("reset").clicked() {
            *settings = PhysicsSettings::default();

            for (mut velocity, mut transform) in &mut query {
                transform.translation = Vec3::new(0.0, 0.0, 0.0);
                velocity.0 = INITAL_VELOCITY;
            }
        }
    });
}

fn apply_physics(
    mut query: Query<&mut Velocity, With<Ball>>,
    settings: Res<PhysicsSettings>,
    time: Res<Time>,
) {
    for mut velocity in &mut query {
        velocity.0.y += settings.gravity * time.delta_secs();
    }
}

fn move_ball(time: Res<Time>, mut query: Query<(&Velocity, &mut Transform), With<Ball>>) {
    for (velocity, mut transform) in &mut query {
        transform.translation.x += velocity.0.x * time.delta_secs();
        transform.translation.y += velocity.0.y * time.delta_secs();
    }
}

fn bounce_ball(
    mut query: Query<(&mut Velocity, &mut Transform), With<Ball>>,
    window: Single<&Window>,
    settings: Res<PhysicsSettings>,
) {
    let win_height = window.height();
    let win_width = window.width();

    let half_ball = BALL_SIZE / 2.0;

    let left_bound = -win_width / 2.0 + half_ball;
    let right_bound = win_width / 2.0 - half_ball;
    let lower_bound = -win_height / 2.0 + half_ball;
    let upper_bound = win_height / 2.0 - half_ball;

    for (mut velocity, mut transform) in &mut query {
        let pos = transform.translation;
        let mut vel = velocity.0;

        if pos.x <= left_bound && vel.x < 0.0 {
            let normal = Vec2::new(1.0, 0.0);
            let dot = vel.dot(normal);

            vel = vel - 2.0 * dot * normal;
            vel *= settings.velocity_mult;
            transform.translation.x = left_bound;
        } else if pos.x >= right_bound && vel.x > 0.0 {
            let normal = Vec2::new(-1.0, 0.0);
            let dot = vel.dot(normal);

            vel = vel - 2.0 * dot * normal;
            vel *= settings.velocity_mult;
            transform.translation.x = right_bound;
        }

        if pos.y <= lower_bound && vel.y < 0.0 {
            let normal = Vec2::new(0.0, 1.0);
            let dot = vel.dot(normal);

            vel = vel - 2.0 * dot * normal;
            vel *= settings.velocity_mult;
            transform.translation.y = lower_bound;
        } else if pos.y >= upper_bound && vel.y > 0.0 {
            let normal = Vec2::new(0.0, -1.0);
            let dot = vel.dot(normal);

            vel = vel - 2.0 * dot * normal;
            vel *= settings.velocity_mult;
            transform.translation.y = upper_bound;
        }

        velocity.0 = vel;
    }
}
