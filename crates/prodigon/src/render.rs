//! Retro rendering. Reads simulation data and never writes it.

pub mod actors;
pub mod arms;
pub mod dummies;
pub mod fx;
pub mod geometry;
pub mod guns;
pub mod model;
pub mod monsters;
pub mod props;
pub mod skins;
pub mod textures;
pub mod vanguards;
pub mod viewmodel;
pub mod world;

use bevy::{
    asset::{embedded_asset, embedded_path},
    camera::RenderTarget,
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    mesh::MeshVertexBufferLayoutRef,
    pbr::{Material, MaterialPipeline, MaterialPipelineKey, MaterialPlugin},
    prelude::*,
    reflect::TypePath,
    render::render_resource::{
        AsBindGroup, Extent3d, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
        TextureFormat,
    },
    shader::ShaderRef,
    window::PrimaryWindow,
};
use bevy_egui::{
    EguiGlobalSettings, EguiTextureHandle, EguiUserTextures, PrimaryEguiContext, egui,
};
use prodigon_sim::player::Player;

use crate::{
    controls::Look,
    flow::{Screen, SettingsOrigin},
    settings::Settings,
};

/// Height of the low resolution 3D image.
const SCENE_HEIGHT: u32 = 300;

/// Per-material values the retro shader reads.
#[derive(Clone, Copy, ShaderType, Debug, PartialEq)]
pub struct RetroParams {
    pub tint: Vec4,
    pub glow: Vec4,
    pub jitter: f32,
    pub desaturate: f32,
    pub brightness: f32,
    /// Time driving the liquid ripple; zero leaves the texture still.
    pub warp: f32,
    /// Torchlight added in proportion to vertex alpha; `w` marks level geometry.
    pub torch: Vec4,
    /// Position and radius, then colour, of up to four short-lived lights.
    pub lights: [Vec4; 8],
}

impl Default for RetroParams {
    fn default() -> Self {
        Self {
            tint: Vec4::ONE,
            glow: Vec4::ZERO,
            jitter: 1.0,
            desaturate: 0.0,
            brightness: 1.0,
            warp: 0.0,
            torch: Vec4::ZERO,
            lights: [Vec4::ZERO; 8],
        }
    }
}

/// The only material in the world: unlit, affine, jittered.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct RetroMaterial {
    #[uniform(0)]
    pub params: RetroParams,
    #[texture(1)]
    #[sampler(2)]
    pub texture: Handle<Image>,
}

fn shader() -> ShaderRef {
    bevy::asset::AssetPath::from_path_buf(embedded_path!("render/retro.wesl"))
        .with_source("embedded")
        .into()
}

impl Material for RetroMaterial {
    fn vertex_shader() -> ShaderRef {
        shader()
    }

    fn fragment_shader() -> ShaderRef {
        shader()
    }

    /// Only what is made see-through is blended.
    fn alpha_mode(&self) -> AlphaMode {
        if self.params.tint.w < 1.0 {
            AlphaMode::Blend
        } else {
            AlphaMode::Opaque
        }
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    /// Makes flat shapes visible from both sides.
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // Flat rings and telegraphs must be visible from either side.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// Global look overrides: fades, blackout and death desaturation.
#[derive(Resource, Clone, Copy)]
pub struct Mood {
    pub brightness: f32,
    pub desaturate: f32,
    /// Colour the torches are giving off this instant.
    pub torch: Vec3,
    /// Short-lived lights in the layout of [`RetroParams::lights`].
    pub lights: [Vec4; 8],
}

impl Default for Mood {
    fn default() -> Self {
        Self {
            brightness: 1.0,
            desaturate: 0.0,
            torch: Vec3::ZERO,
            lights: [Vec4::ZERO; 8],
        }
    }
}

/// Marks the camera that renders the 3D world.
#[derive(Component)]
pub struct WorldCamera;

/// The low resolution image and its handle inside egui.
#[derive(Resource)]
pub struct Scene {
    pub image: Handle<Image>,
    pub egui: egui::TextureId,
}

/// Present only when rendering without a window.
#[derive(Resource)]
pub struct OffscreenOutput(pub Handle<Image>);

pub const OFFSCREEN_SIZE: (u32, u32) = (1280, 720);

/// Draws the world in the low resolution retro style.
pub struct RenderPlugin {
    pub offscreen: bool,
}

/// Orders systems that depend on where the camera ended up.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct CameraSet;

impl Plugin for RenderPlugin {
    /// Registers the retro material, cameras and scene.
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "render/retro.wesl");
        app.add_plugins(MaterialPlugin::<RetroMaterial>::default())
            .init_resource::<Mood>()
            .add_systems(
                PreStartup,
                (textures::build, cameras(self.offscreen)).chain(),
            )
            .add_systems(
                Update,
                (resize_scene, place_camera.in_set(CameraSet)).chain(),
            )
            .add_systems(PostUpdate, apply_mood)
            .add_plugins((
                vanguards::VanguardPlugin,
                dummies::DummyPlugin,
                world::WorldPlugin,
                actors::ActorPlugin,
                fx::FxPlugin,
                arms::ArmsPlugin,
                viewmodel::ViewmodelPlugin,
            ));
    }
}

/// Sets up the world camera and the interface camera.
fn cameras(
    offscreen: bool,
) -> impl FnMut(Commands, ResMut<Assets<Image>>, ResMut<EguiUserTextures>, ResMut<EguiGlobalSettings>)
{
    move |mut commands, mut images, mut egui_textures, mut egui_settings| {
        egui_settings.auto_create_primary_context = false;
        let mut scene = Image::new_target_texture(
            640,
            SCENE_HEIGHT,
            TextureFormat::Rgba8Unorm,
            Some(TextureFormat::Rgba8UnormSrgb),
        );
        scene.sampler = bevy::image::ImageSampler::nearest();
        let scene = images.add(scene);
        let id = egui_textures.add_image(EguiTextureHandle::Strong(scene.clone()));
        commands.insert_resource(Scene {
            image: scene.clone(),
            egui: id,
        });

        commands.spawn((
            WorldCamera,
            Camera3d::default(),
            Camera {
                order: -1,
                clear_color: Color::srgb_u8(8, 8, 9).into(),
                ..default()
            },
            RenderTarget::Image(scene.into()),
            Tonemapping::None,
            DebandDither::Disabled,
            Msaa::Off,
            Projection::Perspective(PerspectiveProjection {
                near: 0.02,
                far: 120.0,
                ..default()
            }),
        ));

        let ui = commands
            .spawn((Camera2d, Msaa::Off, PrimaryEguiContext))
            .id();
        if offscreen {
            let (width, height) = OFFSCREEN_SIZE;
            let output = images.add(Image::new_target_texture(
                width,
                height,
                TextureFormat::Rgba8UnormSrgb,
                None,
            ));
            commands
                .entity(ui)
                .insert(RenderTarget::Image(output.clone().into()));
            commands.insert_resource(OffscreenOutput(output));
        }
    }
}

/// Keeps the low resolution image at the window's aspect ratio.
fn resize_scene(
    scene: Res<Scene>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut images: ResMut<Assets<Image>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let (w, h) = (window.width(), window.height());
    if w < 1.0 || h < 1.0 {
        return;
    }
    let width = (SCENE_HEIGHT as f32 * w / h).round().clamp(360.0, 1600.0) as u32;
    if images.get(&scene.image).is_some_and(|i| i.width() != width)
        && let Some(mut image) = images.get_mut(&scene.image)
    {
        image.resize(Extent3d {
            width,
            height: SCENE_HEIGHT,
            depth_or_array_layers: 1,
        });
    }
}

/// Whether the camera should show the run rather than the menu room.
pub fn viewing_run(screen: Screen, origin: Screen) -> bool {
    match screen {
        Screen::InGame | Screen::Paused | Screen::GameOver | Screen::Station | Screen::Debrief => {
            true
        }
        Screen::Settings | Screen::Saves => origin == Screen::Paused,
        Screen::MainMenu | Screen::Intro => false,
    }
}

/// Puts the camera where the current screen needs it.
fn place_camera(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    state: Res<State<Screen>>,
    origin: Res<SettingsOrigin>,
    settings: Res<Settings>,
    player: Res<Player>,
    look: Res<Look>,
    feel: Res<fx::Feel>,
    scene: Res<Scene>,
    images: Res<Assets<Image>>,
    mut camera: Single<(&mut Transform, &mut Projection), With<WorldCamera>>,
    mut eye_height: Local<f32>,
) {
    let (transform, projection) = &mut *camera;
    let mut fov = settings.fov;
    if viewing_run(*state.get(), origin.0) {
        let alpha = if *state.get() == Screen::InGame {
            fixed.overstep_fraction()
        } else {
            1.0
        };
        let feet = player.previous_pos.lerp(player.pos, alpha);
        let target = player.eye().y - player.pos.y;
        // Ease between standing and crouching.
        if *eye_height == 0.0 {
            *eye_height = target;
        }
        *eye_height += (target - *eye_height) * (time.delta_secs() * 14.0).min(1.0);
        let (lift, tilt) = feel.camera(time.elapsed_secs());
        transform.translation = feet + Vec3::Y * (*eye_height + lift);
        transform.rotation = Quat::from_euler(
            EulerRot::YXZ,
            look.yaw + tilt.y,
            look.pitch + tilt.x,
            tilt.z,
        );
        if player.arsenal.zoomed {
            fov *= 0.4;
        }
    } else {
        // A slow pan through the idle room behind the menus.
        let angle = time.elapsed_secs() * 0.07;
        let eye = Vec3::new(
            angle.sin() * 5.5,
            2.6 + (angle * 1.7).sin() * 0.3,
            -4.0 + angle.cos() * 5.0,
        );
        **transform = Transform::from_translation(eye)
            .looking_at(Vec3::new(angle.sin() * -2.0, 1.7, -14.0), Vec3::Y);
    }
    let aspect = images
        .get(&scene.image)
        .map_or(16.0 / 9.0, |i| i.width() as f32 / i.height() as f32);
    if let Projection::Perspective(perspective) = &mut **projection {
        let horizontal = fov.clamp(20.0, 130.0).to_radians();
        perspective.fov = 2.0 * ((horizontal / 2.0).tan() / aspect).atan();
    }
}

/// Pushes the global look and the moving lights to every material.
fn apply_mood(
    mood: Res<Mood>,
    settings: Res<Settings>,
    time: Res<Time>,
    mut materials: ResMut<Assets<RetroMaterial>>,
) {
    let jitter = if settings.jitter { 1.0 } else { 0.0 };
    // Stepped, as the look is: a material is only uploaded again when what it
    // shows has visibly changed, not on every frame a flame wavers.
    let step = |v: Vec4| (v * 32.0).round() / 32.0;
    let lights = mood.lights.map(step);
    let torch = step(mood.torch.extend(1.0));
    let brightness = (mood.brightness * 64.0).round() / 64.0;
    let desaturate = (mood.desaturate * 32.0).round() / 32.0;
    let ripple = 1.0 + (time.elapsed_secs() * 15.0).floor() / 15.0;
    let apply = |current: RetroParams| {
        let mut next = RetroParams {
            jitter,
            brightness,
            desaturate,
            lights,
            ..current
        };
        if next.torch.w > 0.0 {
            next.torch = torch;
        }
        if next.warp > 0.0 {
            next.warp = ripple;
        }
        next
    };
    let stale: Vec<_> = materials
        .iter()
        .filter(|(_, m)| apply(m.params) != m.params)
        .map(|(id, _)| id)
        .collect();
    for id in stale {
        if let Some(mut material) = materials.get_mut(id) {
            material.params = apply(material.params);
        }
    }
}
