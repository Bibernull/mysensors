use num_derive::FromPrimitive;
use serde::{Deserialize, Serialize};

use crate::types::SubType;

#[derive(Debug, Default, Copy, Clone, PartialEq, FromPrimitive, Serialize, Deserialize, Hash, Eq)]
#[repr(u8)]
pub enum CommandType {
    Present,
    Set,
    Req,
    Internal,
    Stream,
    Reqd,
    #[default]
    Unknown,
    // Reserved6,
    // Invalid,
}

impl Into<u8> for CommandType {
    fn into(self) -> u8 {
        self as u8
    }
}

impl From<SubType> for CommandType {
    fn from(sub_type: SubType) -> Self {
        match sub_type {
            SubType::Present(_) => Self::Present,
            SubType::Set(_) => Self::Set,
            SubType::Req(_) => Self::Req,
            SubType::Reqd(_) => Self::Reqd,
            SubType::Internal(_) => Self::Internal,
            SubType::Stream(_) => Self::Stream,
            SubType::Unknown(_) => Self::Unknown,
        }
    }
}

pub const LABEL: &'static [&'static str] = &[
    "PRESENT", "SET", "REQ", "INTRNL", "STREAM", "REQD", "UNKNWN",
    // "RSRVD",
    // "INVLD",
];
