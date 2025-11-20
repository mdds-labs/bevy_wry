use bevy::app::AppExit;
use bevy::color::palettes::css::PURPLE;
use bevy::prelude::*;
use bevy_wry::components::webview::WebViewBundleBuilder;
use bevy_wry::events::OutWryEvent;
use bevy_wry::{register_incoming_event, register_outgoing_event, BevyWryPlugin};
use serde::{Deserialize, Serialize};
use std::env;
const WEBVIEW_NAME: &str = "MAIN_WEBVIEW";

#[derive(Clone, Deserialize)]
enum InCommandEnum {
    Rotate { angle: f32 },
    Exit,
}

/// Command arriving from WebView
#[derive(EntityEvent, Clone, Deserialize)]
struct InCommand {
    entity: Entity,
    command: InCommandEnum,
}

#[derive(Clone, Serialize)]
enum OutCommandEnum {
    ShowButton,
}

/// Command send to webview

#[derive(EntityEvent, Clone, Serialize)]
struct OutCommand {
    entity: Entity,
    command: OutCommandEnum,
}

impl OutWryEvent for OutCommand {
    fn to_script(&self) -> String {
        match self.command {
            OutCommandEnum::ShowButton => "showButton()".to_string(),
        }
    }
}

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::Srgba(PURPLE)))
        .add_plugins(DefaultPlugins)
        .add_plugins(BevyWryPlugin::new(|app| {
            register_incoming_event::<InCommand>(app);
            register_outgoing_event::<OutCommand>(app);
        }))
        .add_systems(Startup, setup)
        .add_observer(in_commands)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d::default());
    commands.spawn((
        Sprite {
            color: Color::srgb(1.0, 1.0, 1.0),
            custom_size: Some(Vec2::new(100.0, 100.0)),
            ..default()
        },
        Transform::from_translation(Vec3::new(-50.0, -50.0, 0.0)),
    ));

    // bevy_wry needs absolute path to files for now
    let manifest_path = env::var("CARGO_MANIFEST_DIR").unwrap();
    let ui_path = format!("file://{manifest_path}/examples/web/ui.html");
    commands.spawn(
        WebViewBundleBuilder::new(WEBVIEW_NAME)
            .with_transparent(true)
            .with_url(ui_path)
            .build(),
    );
}

fn in_commands(
    trigger: On<InCommand>,
    mut commands: Commands,
    mut exit_writer: MessageWriter<AppExit>,
    mut sprite: Query<(&mut Transform, &Sprite)>,
) {
    let event = trigger.event();
    let webview_entity = event.entity;

    match event.command {
        InCommandEnum::Rotate { angle } => {
            let (mut transform, _) = sprite.single_mut().unwrap();
            transform.rotate_z(f32::to_radians(angle));

            let (_, z) = transform.rotation.to_axis_angle();
            if z == f32::to_radians(180.0) {
                commands.trigger(OutCommand {
                    entity: webview_entity,
                    command: OutCommandEnum::ShowButton,
                });
            }
        }
        InCommandEnum::Exit => {
            exit_writer.write(AppExit::Success);
        }
    }
}
