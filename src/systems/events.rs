use bevy::prelude::*;

use crate::components::webview::{WebViewComponent, WebViews};
use crate::events::{InMessageBus, InWryEvent, OutMessageBus, OutWryEvent};

/// Consume all messages from [InMessageBus] and trigger corresponding events.
///
/// Messages stored in [InMessageBus] are received via webview IPC mechanism.
/// Events triggered this way can be received via observer pattern.
pub(crate) fn consume_incoming_events<E>(mut commands: Commands, webviews: Query<&InMessageBus>)
where
    for<'de> E: InWryEvent<'de>,
    for<'a> E: Event<Trigger<'a>: Default>,
{
    for msg_bus in webviews.iter() {
        for msg in msg_bus.read().iter() {
            // println!("processing InCommand IPC msg from webview {:?}", msg);
            if let Ok(event) = serde_json::from_str::<E>(msg) {
                // println!("triggering event:: {:?}", event.event_target());
                commands.trigger(event);
            }
        }
        msg_bus.clear();
    }
}

/// Consume incoming [OutWryEvent] and push it's script representation to [OutMessageBus].
pub(crate) fn produce_out_scripts<E: OutWryEvent>(trigger: On<E>, out_bus: Query<&OutMessageBus>) {
    let event: &E = trigger.event();
    let out_bus = out_bus.get(event.event_target()).unwrap();
    out_bus.write().push(event.to_script());
}

pub(crate) fn produce_outgoing_events(
    webviews: NonSend<WebViews>,
    busses: Query<(&WebViewComponent, &OutMessageBus)>,
) {
    for (webview_component, out_bus) in busses.iter() {
        for msg in out_bus.read().iter() {
            webviews
                .get_webview(&webview_component.webview_name)
                .unwrap()
                .evaluate_script(msg)
                .unwrap();
        }
        out_bus.clear();
    }
}
