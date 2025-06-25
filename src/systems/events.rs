use bevy::prelude::*;

use crate::components::webview::{WebViewComponent, WebViews};
use crate::events::{InMessageBus, InWryEvent, OutMessageBus, OutWryEvent};

/// Consume all messages from [InMessageBus] and trigger corresponding events.
///
/// Messages stored in [InMessageBus] are received via webview IPC mechanism.
/// Events triggered this way can be received via observer pattern.
pub(crate) fn consume_incoming_events<E>(
    mut commands: Commands,
    webviews: Query<(Entity, &InMessageBus)>,
) where
    for<'de> E: InWryEvent<'de>,
{
    for (entity, msg_bus) in webviews.iter() {
        for msg in msg_bus.read().iter() {
            if let Ok(event) = serde_json::from_str::<E>(msg) {
                commands.trigger_targets(event, entity);
            }
        }
        msg_bus.clear();
    }
}

/// Consume incoming [OutWryEvent] and push it's script representation to [OutMessageBus].
pub(crate) fn produce_out_scripts<E: OutWryEvent>(
    trigger: Trigger<E>,
    out_bus: Query<&OutMessageBus>,
) {
    let out_bus = out_bus.get(trigger.target()).unwrap();
    let event: &E = trigger.event();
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
