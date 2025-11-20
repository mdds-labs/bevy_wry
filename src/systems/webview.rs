use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy::winit::WINIT_WINDOWS;
use std::ops::Deref;
use wry::WebViewBuilder;

use crate::components::bounds::{to_webview_bounds, Position, Size};
use crate::components::webview::{Initialized, Source, Transparency, WebViewComponent, WebViews};
use crate::components::Anchor;
use crate::events::{InMessageBus, OutMessageBus};

#[allow(clippy::type_complexity)]
pub fn create_webviews(
    mut commands: Commands,
    mut webviews: NonSendMut<WebViews>,
    webview_entities: Query<
        (
            Entity,
            &WebViewComponent,
            &Anchor,
            &Position,
            &Size,
            &Source,
            &Transparency,
        ),
        Without<Initialized>,
    >,
    primary_window_entity: Query<Entity, With<PrimaryWindow>>,
) {
    WINIT_WINDOWS.with_borrow_mut(|winit_windows| {
        let primary_window = primary_window_entity.single();
        let primary_window = winit_windows.get_window(primary_window.unwrap()).unwrap();
        let window_size = primary_window.inner_size();
        let scale_factor = primary_window.scale_factor();

        for (entity, webview_component, anchor, position, size, source, transparency) in
            webview_entities.iter()
        {
            let bounds = to_webview_bounds(*anchor, position.0, size.0, window_size, scale_factor);
            let builder = WebViewBuilder::new()
                .with_transparent(transparency.0)
                .with_bounds(bounds);

            let builder = match source {
                Source::Url(url) => builder.with_url(url.clone()),
                Source::Html(html) => builder.with_html(html.clone()),
            };

            let in_bus = InMessageBus::default();
            let ipc_bus = in_bus.clone();
            let webview = builder
                .with_ipc_handler(move |request| {
                    // Deserialize request body to JSON
                    let mut json_value: serde_json::Value =
                        match serde_json::from_str(&request.body()) {
                            Ok(val) => val,
                            Err(_) => return, // Ignore malformed JSON, do not push
                        };
                    // Insert "entity" field
                    // Use to_bits() to get the full u64 representation of the Entity
                    // This includes both index and generation in a single value
                    if let serde_json::Value::Object(ref mut obj) = json_value {
                        obj.insert(
                            "entity".to_string(),
                            serde_json::Value::from(entity.to_bits()),
                        );
                    }
                    // Serialize back to string and push
                    if let Ok(serialized) = serde_json::to_string(&json_value) {
                        ipc_bus.write().push(serialized);
                    }
                })
                .build_as_child(primary_window.deref())
                .unwrap();

            let WebViewComponent { webview_name } = webview_component;
            webviews.insert(webview_name.clone(), webview);

            commands
                .entity(entity)
                .insert(Initialized)
                .insert(in_bus)
                .insert(OutMessageBus::default());
        }
    });
}

pub fn keep_webviews_in_bounds(
    webviews: NonSendMut<WebViews>,
    primary_window_entity: Query<Entity, With<PrimaryWindow>>,
    webview_entities: Query<(&WebViewComponent, &Position, &Size, &Anchor), With<Initialized>>,
) {
    WINIT_WINDOWS.with_borrow_mut(|winit_windows| {
        let primary_window = primary_window_entity.single();
        let winit_window = winit_windows.get_window(primary_window.unwrap()).unwrap();
        let scale_factor = winit_window.scale_factor();
        let window_size = winit_window.inner_size();
        for (webview_component, position, size, anchor) in webview_entities.iter() {
            let WebViewComponent { webview_name } = webview_component;
            let webview = webviews.get_webview(webview_name).expect(
                "WebView with 'Initialized' component should be present in WebViews resource",
            );
            let bounds = to_webview_bounds(*anchor, position.0, size.0, window_size, scale_factor);
            webview.set_bounds(bounds).unwrap();
        }
    });
}
