use serde::{Deserialize, Serialize};
use std::{
    cell::RefCell, collections::HashMap, fmt::{self, Display, Formatter}
};

use crate::{
    message::MessageLike,
    types::{SensorType, SubType, ValueType},
};

#[derive(Debug, Default, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct Sensor {
    pub id: u8,
    pub node_id: u8,
    pub index: usize,
    pub name: String,
    pub sub_type: Option<SensorType>,
    pub attributes: RefCell<HashMap<ValueType, String>>,
}

impl Display for Sensor {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(
            f,
            "Sensor: N{:<3} {:<3} {} {} {:?}",
            self.node_id,
            self.id,
            self.name,
            self.sub_type.unwrap_or_default(),
            self.attributes,
        )
    }
}

impl Sensor {
    pub fn new(id: u8, node_id: u8, sub_type: Option<SensorType>) -> Self {
        Sensor {
            id,
            node_id,
            index: 0,
            name: String::new(),
            sub_type,
            attributes: RefCell::new(HashMap::new()),
        }
    }

    pub fn update(&mut self, msg: &impl MessageLike) {
        match msg.sub_type() {
            SubType::Present(sub_type) => {
                let name = msg.payload_str();
                self.sub_type = Some(sub_type);
                if !name.is_empty() {
                    self.name.replace_range(.., name.as_str());
                }
                if self.name.is_empty() && self.sub_type.is_some() {
                    self.name = self.sub_type.unwrap().to_string();
                }
            }
            SubType::Set(value_type) => {
                self.attributes.borrow_mut().insert(value_type, msg.payload_str());
            }
            _ => {}
        };
    }

    pub fn get_attr(&self, attr_type: &ValueType) -> Option<String> {
        self.attributes.borrow().get(attr_type).cloned()
    }
    pub fn has_attr(&self, attr_type: &ValueType) -> bool {
        self.attributes.borrow().contains_key(attr_type)
    }

    pub fn is_type(&self, other_type: &SensorType) -> bool {
        match &self.sub_type {
            Some(sub_type) => sub_type == other_type,
            _ => false
        }
    }
}
