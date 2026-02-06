use std::fmt::{Display, Formatter, Result as FmtResult};

use bytes::Bytes;
use chrono::{NaiveDateTime, ParseResult};
use num::FromPrimitive;
use serde::{Deserialize, Serialize};

use crate::format::format_message;
use crate::types::{CommandType, InternalType, SubType};

pub const TIMESTAMP_FMT: &'static str = "%Y-%m-%dT%H:%M:%S%.3f";

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Hash, Eq)]
pub enum Direction {
    #[default]
    Out,
    In,
}

impl Display for Direction {
    fn fmt(&self, f: &mut Formatter) -> FmtResult {
        match self {
            Direction::Out => write!(f, "=>"),
            Direction::In => write!(f, "<="),
        }
    }
}


#[allow(dead_code)]
pub trait MessageLike: Sized + std::fmt::Debug {
    fn new<S: Into<String>>(topic: S) -> Result<Self, String> {
        let mut topic: String = topic.into();
        let idx = topic.find('/').unwrap_or_default();
        let command = topic.split_off(idx + 1);
        let is_in = topic.ends_with("-in/");
        let dir = if is_in { Direction::In } else { Direction::Out };

        let split: Vec<&str> = command.splitn(5, '/').collect();
        // let remaining = 6-split.len();
        // if remaining > 1 {
        //     error!("topic: {topic} cmd: {command}");
        //     for _ in 0..remaining {
        //         split.push("");
        //     }
        // }
        Self::from_parts(&split, dir)
    }

    fn with_payload<S: Into<String>>(topic: S, payload: Bytes) -> Result<Self, String> {
        Ok(Self::new(topic)?.set_payload(payload))
    }

    fn from_parts(split: &Vec<&str>, dir: Direction) -> Result<Self, String> {
        if split.len() < 5 {
            return Err(format!("Invalid Message length {}", split.len()));
        }
        let parts: Vec<u8> = split[..5]
            .into_iter()
            .map(|&s| String::from(s).parse().unwrap_or_default())
            .collect();

        Ok(Self::from_bytes(&parts, dir))
    }

    fn from_bytes(bytes: &Vec<u8>, dir: Direction) -> Self;

    fn parse_timestamp<S: Into<String>>(timestamp: S) -> ParseResult<NaiveDateTime> {
        NaiveDateTime::parse_from_str(&timestamp.into(), &TIMESTAMP_FMT)
    }

    fn set_payload(self, payload: Bytes) -> Self;
    fn set_time(self, time: NaiveDateTime) -> Self;

    fn node_id(&self) -> u8;
    fn child_id(&self) -> u8;
    fn dir(&self) -> Direction;
    fn cmd_type(&self) -> CommandType;
    fn sub_type(&self) -> SubType;
    fn echo(&self) -> bool;
    fn time(&self) -> NaiveDateTime;

    fn payload_vec(&self) -> Vec<u8>;
    fn payload_str(&self) -> String {
        String::from_utf8(self.payload_vec()).unwrap()
    }

    fn is_set(&self) -> bool {
        if !matches!(self.dir(), Direction::Out) {
            return false;
        }

        matches!(self.sub_type(), SubType::Set(_))
    }
    fn is_presentation(&self) -> bool {
        if !matches!(self.dir(), Direction::Out) {
            return false;
        }

        matches!(self.sub_type(), SubType::Present(_) | SubType::Internal(InternalType::SketchName))
    }
}

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize, Hash, Eq)]
pub struct Message {
    pub dir: Direction,
    pub node_id: u8,
    pub child_id: u8,
    pub cmd_type: CommandType,
    pub echo: bool,
    pub sub_type: SubType,
    pub time: NaiveDateTime,
    pub payload: Bytes,
    // pub node: Option<&'a Node>,
    // pub sensor: Option<&'a Sensor>,
}

impl Message {
}

impl MessageLike for Message {
    fn from_bytes(bytes: &Vec<u8>, dir: Direction) -> Self {
        let node_id = bytes[0];
        let child_id = bytes[1];
        let cmd_index = bytes[2];
        let cmd_type = CommandType::from_u8(cmd_index).unwrap_or_default();
        let echo = bytes[3] == 1;
        let type_index = bytes[4];
        let sub_type = SubType::from((cmd_type, type_index));
        let time = chrono::Local::now().naive_local();

        Self {
            dir,
            node_id,
            child_id,
            cmd_type,
            echo,
            sub_type,
            time,
            payload: Bytes::new(),
        }
    }

    fn set_payload(mut self, payload: Bytes) -> Self {
        self.payload = payload;
        self
    }
    fn set_time(mut self, time: NaiveDateTime) -> Self {
        self.time = time;
        self
    }
    fn node_id(&self) -> u8 {
        self.node_id
    }
    fn child_id(&self) -> u8 {
        self.child_id
    }
    fn dir(&self) -> Direction {
        self.dir
    }
    fn cmd_type(&self) -> CommandType {
        self.cmd_type
    }
    fn sub_type(&self) -> SubType {
        self.sub_type
    }
    fn echo(&self) -> bool {
        self.echo
    }
    fn payload_vec(&self) -> Vec<u8> {
        self.payload.to_vec()
    }
    fn time(&self) -> NaiveDateTime {
        self.time
    }
}

impl Display for Message {
    fn fmt(&self, f: &mut Formatter) -> FmtResult {
        let output = format_message(self, None);
        write!(f, "{}", output)
    }
}

#[cfg(test)]
mod test {
    use chrono::NaiveDateTime;

    use crate::message::{MessageLike, TIMESTAMP_FMT};

    use super::Message;

    #[test]
    fn timestamp() {
        let tstr = "2025-02-26T17:27:59.068Z";

        println!("Timestamp: {tstr:?}");
        println!("{:?}", NaiveDateTime::parse_from_str(tstr, TIMESTAMP_FMT));
    }

    #[test]
    fn le_bytes() {
        let msg = Message::new("prefix/1/2/2/0/4").unwrap();
        let bytes: [u8; 4] = [1, 0, 0, 0];
        let id = u32::from_le_bytes(bytes);
        println!("{bytes:?} {id:?} {id:#034b}");

        let bytes: [u8; 4] = [
            msg.node_id,
            msg.child_id,
            msg.cmd_type as u8,
            msg.sub_type.into(),
        ];
        let id = u32::from_le_bytes(bytes);
        println!("{bytes:?} {id:?} {id:#034b}");
    }

    #[test]
    fn be_bytes() {
        let msg = Message::new("prefix/1/2/2/0/4").unwrap();
        let bytes: [u8; 4] = [1, 0, 0, 0];
        let id = u32::from_be_bytes(bytes);
        println!("{bytes:?} {id:?} {id:#034b}");

        let bytes: [u8; 4] = [
            msg.node_id,
            msg.child_id,
            msg.cmd_type as u8,
            msg.sub_type.into(),
        ];
        let id = u32::from_be_bytes(bytes);
        println!("{bytes:?} {id:?} {id:#034b}");
    }
}
