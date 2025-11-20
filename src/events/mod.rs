pub mod error;

use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

pub trait OutWryEvent: EntityEvent + Serialize + Send {
    fn to_script(&self) -> String;
}

pub trait InWryEvent<'de>: EntityEvent + Deserialize<'de> + Send {}
impl<'de, T> InWryEvent<'de> for T where T: EntityEvent + Deserialize<'de> + Send {}

#[derive(Deserialize, Serialize, Message)]
pub struct EmptyOutMessage;

#[derive(Deserialize, Serialize, Message)]
pub struct EmptyInMessage;

/// MessageBus gathers all webview Messages.
#[derive(Deref, Debug)]
pub struct MessageBus {
    messages: Arc<RwLock<Vec<String>>>,
}

impl MessageBus {
    pub fn write(&self) -> RwLockWriteGuard<'_, Vec<String>> {
        self.messages.write().unwrap()
    }

    pub fn read(&self) -> RwLockReadGuard<'_, Vec<String>> {
        self.messages.read().unwrap()
    }

    pub fn clear(&self) {
        self.messages.write().unwrap().clear();
    }
}

impl Default for MessageBus {
    fn default() -> Self {
        Self {
            messages: Arc::new(RwLock::new(Vec::new())),
        }
    }
}

impl Clone for MessageBus {
    fn clone(&self) -> Self {
        Self {
            messages: self.messages.clone(),
        }
    }
}

#[derive(Component, Deref, Default, Debug)]
pub struct InMessageBus(MessageBus);

#[derive(Component, Deref, Default, Debug)]
pub struct OutMessageBus(MessageBus);
