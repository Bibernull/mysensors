use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt::{self, Display, Formatter};

use crate::message::MessageLike;
use crate::{
    sensor::Sensor,
    types::{InternalType, SubType, BROADCAST_ID},
};

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub id: u8,
    pub name: String,
    pub index: usize,
    pub children: HashMap<u8, Sensor>,
}

impl Display for Node {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "Node: N{:<3} {}", self.id, self.name)
    }
}

impl Node {
    pub fn new(id: u8) -> Self {
        Node {
            id,
            name: String::new(),
            index: 0,
            children: HashMap::new(),
        }
    }

    pub fn from_message(msg: &impl MessageLike) -> Self {
        Node::new(msg.node_id())
    }

    pub fn update(&mut self, msg: &impl MessageLike) {
        let child_id = msg.child_id();
        match msg.sub_type() {
            SubType::Set(_) if child_id != BROADCAST_ID => {
                let sensor = self.ensure_child(child_id);
                sensor.update(msg);
            }
            SubType::Present(_) if child_id != BROADCAST_ID => {
                let _ = self.ensure_child(child_id);
                let id_str = &self.id.to_string();
                let node_name = &self.name;

                let mut ids: Vec<u8> = self.children.keys().cloned().collect();
                let sensor = self.children.get_mut(&child_id).unwrap();
                sensor.update(msg);

                if !node_name.is_empty() && sensor.name.starts_with(node_name) {
                    sensor.name = sensor.name.replacen(node_name, "", 1);
                    sensor.name = String::from(sensor.name.trim_start());
                }
                if !sensor.name.is_empty() && sensor.name.starts_with(id_str) {
                    sensor.name = sensor.name.replacen(id_str, "", 1);
                    sensor.name = String::from(sensor.name.trim_start());
                }

                ids.sort_unstable();
                sensor.index = ids.iter().position(|&id| id == sensor.id).unwrap();
            }
            SubType::Internal(InternalType::SketchName) => {
                let name = msg.payload_str();
                if !name.is_empty() {
                    self.name.replace_range(.., name.as_str());
                }
            }
            _ => (),
        }
    }

    pub fn child(&self, id: u8) -> Option<&Sensor> {
        self.children.get(&id)
    }

    fn ensure_child(&mut self, id: u8) -> &mut Sensor {
        self.children
            .entry(id)
            .or_insert_with(|| Sensor::new(id, self.id, None))
    }
}
