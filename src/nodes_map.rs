use std::error::Error;
use std::fs::canonicalize;
use std::fs::File;
use std::io::BufReader;
use std::io::BufWriter;
use std::ops::DerefMut;
use std::ops::Deref;
use std::collections::HashMap;
use std::path::Path;
use std::time::Instant;
use serde::{Deserialize, Serialize};

use crate::node::Node;
use crate::message::MessageLike;
use crate::sensor::Sensor;
use crate::types::InternalType;
use crate::types::SubType;

pub(crate) type NodeMap = HashMap<u8, Node>;

#[derive(Default, Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct NodesMap {
    pub nodes: HashMap<u8, Node>,
    #[serde(skip)]
    pub serialize_debounce: Option<Instant>,
}

impl Deref for NodesMap {
    type Target = NodeMap;

    fn deref(&self) -> &Self::Target {
        &self.nodes
    }
}

impl DerefMut for NodesMap {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.nodes
    }
}

impl IntoIterator for NodesMap {
    type Item = (u8, Node);
    type IntoIter = <HashMap<u8, Node> as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.nodes.into_iter()
    }
}

impl NodesMap {
    pub fn new() -> Self {
        Self {
            nodes: HashMap::new(),
            serialize_debounce: None,
        }
    }

    pub fn serialize<P: AsRef<Path>>(&self, path: P) -> Result<(), Box<dyn Error>> {
        let mut records: Vec<&Node> = self.nodes.values().collect();
        records.sort_unstable_by_key(|&n| n.id);

        let file = File::create(path)?;
        let writer = BufWriter::new(file);
        serde_json::to_writer_pretty(writer, &records)?;

        Ok(())
    }

    pub fn deserialize<P: AsRef<Path>>(path: P) -> Result<NodesMap, Box<dyn Error>> {
        let file = File::open(canonicalize(path)?)?;
        let reader = BufReader::new(file);

        let nodes: Vec<Node> = serde_json::from_reader(reader)?;
        let mut map: NodesMap = NodesMap::new();
        for node in nodes {
            map.insert(node.id, node);
        }
        Ok(map)
    }

    pub fn node_index(&mut self, node_id: u8) -> usize {
        let mut ids: Vec<u8> = self.nodes.keys().cloned().collect();
        ids.sort_unstable();
        ids.iter().position(|&id| id == node_id).unwrap()
    }

    pub fn entry(&mut self, msg: &impl MessageLike) -> &Node {
        let node_id = msg.node_id();
        let _ = self
            .nodes
            .entry(node_id)
            .or_insert_with(|| Node::from_message(msg));

        let index = self.node_index(node_id);
        let node = self.nodes.get_mut(&node_id).unwrap();
        node.index = index;

        if msg.is_presentation() || msg.is_set() {
            node.update(msg);

            if msg.payload_str().is_empty()
                && matches!(msg.sub_type(), SubType::Internal(InternalType::SketchName))
            {
                node.name = " ".to_owned();
            }

            self.serialize_debounce = Some(Instant::now());
        }

        self.nodes.get(&node_id).unwrap()
    }

    pub fn sensor(&self, node_id: u8, child_id: u8) -> Option<&Sensor> {
        self.nodes.get(&node_id)?.children.get(&child_id)
    }
}
