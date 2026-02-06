pub mod command;
pub mod internal;
pub mod sensor;
pub mod stream;
pub mod value;

use core::fmt;
use std::str::FromStr;

use num::FromPrimitive;

pub use command::{CommandType, LABEL as COMMAND_LABEL};
pub use internal::{InternalType, LABEL as INTERNAL_LABEL};
pub use sensor::{SensorType, LABEL as SENSOR_LABEL};
use serde::{Deserialize, Serialize};
pub use stream::{StreamType, LABEL as STREAM_LABEL};
pub use value::{ValueType, LABEL as VALUE_LABEL};

// pub const GATEWAY_ID: u8 = 0;
pub const BROADCAST_ID: u8 = 255;

#[macro_export]
macro_rules! try_from_str_for_sub_type {
    ( $sub_type:ident, $labels:ident, $e:literal) => {

        impl fmt::Display for $sub_type {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", $labels[*self as usize])
            }
        }

        impl TryFrom<&str> for $sub_type {
            type Error = &'static str;
            fn try_from(s: &str) -> Result<Self, Self::Error> {
                let mut iter = $labels.iter();
                if let Some(t_index) = iter.position(|&l| s.eq_ignore_ascii_case(l)) {
                    return Ok($sub_type::from_u8(t_index as u8).unwrap());
                } else {
                    return Err($e);
                }
            }
        }
    };
}

try_from_str_for_sub_type!(CommandType, COMMAND_LABEL, "Invalid Command type");
try_from_str_for_sub_type!(SensorType, SENSOR_LABEL, "Invalid Sensor type");
try_from_str_for_sub_type!(ValueType, VALUE_LABEL, "Invalid Var type");
try_from_str_for_sub_type!(InternalType, INTERNAL_LABEL, "Invalid Internal type");
try_from_str_for_sub_type!(StreamType, STREAM_LABEL, "Invalid Stream type");

#[derive(Debug, PartialEq, Copy, Clone, Serialize, Deserialize, Hash, Eq)]
pub enum SubType {
    Present(SensorType),
    Set(ValueType),
    Req(ValueType),
    Reqd(ValueType),
    Internal(InternalType),
    Stream(StreamType),
    Unknown(u8),
}

impl SubType {
    pub fn is_value(&self, value_type: ValueType) -> bool {
        match *self {
            SubType::Set(v) => v == value_type,
            SubType::Req(v) => v == value_type,
            SubType::Reqd(v) => v == value_type,
            _ => false,
        }
    }
}

impl Default for SubType {
    fn default() -> Self {
        SubType::Unknown(0)
    }
}

impl fmt::Display for SubType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            SubType::Present(sub) => write!(f, "{}", sub),
            SubType::Set(sub) => write!(f, "{}", sub),
            SubType::Req(sub) => write!(f, "{}", sub),
            SubType::Reqd(sub) => write!(f, "{}", sub),
            SubType::Internal(sub) => write!(f, "{}", sub),
            SubType::Stream(sub) => write!(f, "{}", sub),
            SubType::Unknown(_) => write!(f, "UNKNOWN"),
        }
    }
}

impl Into<usize> for SubType {
    fn into(self) -> usize {
        Into::<u8>::into(self) as usize
    }
}

impl Into<u8> for SubType {
    fn into(self) -> u8 {
        match self {
            SubType::Present(sub) => sub as u8,
            SubType::Set(sub) => sub as u8,
            SubType::Req(sub) => sub as u8,
            SubType::Reqd(sub) => sub as u8,
            SubType::Internal(sub) => sub as u8,
            SubType::Stream(sub) => sub as u8,
            SubType::Unknown(sub) => sub,
        }
    }
}

impl From<(u8, u8)> for SubType {
    fn from(tuple: (u8, u8)) -> Self {
        let (cmd_index, type_index) = tuple;
        let Some(cmd) = CommandType::from_u8(cmd_index) else {
            return SubType::Unknown(type_index);
            // return Err("Invalid CommandType");
        };
        return SubType::from((cmd, type_index));
    }
}

impl From<(CommandType, u8)> for SubType {
    fn from(tuple: (CommandType, u8)) -> Self {
        let (cmd, type_index) = tuple;
        let r = match cmd {
            CommandType::Present => Self::Present(SensorType::from_u8(type_index).unwrap()),
            CommandType::Set => Self::Set(ValueType::from_u8(type_index).unwrap()),
            CommandType::Req => Self::Req(ValueType::from_u8(type_index).unwrap()),
            CommandType::Reqd => Self::Reqd(ValueType::from_u8(type_index).unwrap()),
            CommandType::Internal => Self::Internal(InternalType::from_u8(type_index).unwrap()),
            CommandType::Stream => Self::Stream(StreamType::from_u8(type_index).unwrap()),
            CommandType::Unknown => Self::Unknown(type_index),
        };
        return r;
    }
}
impl From<&str> for SubType {
    fn from(s: &str) -> Self {
        SubType::from_str(s).unwrap()
    }
}

impl FromStr for SubType {
    type Err = &'static str;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // println!("Exclude string: {}", s);
        if let Ok(sub_type) = SensorType::try_from(s) {
            return Ok(SubType::Present(sub_type));
        }

        if let Ok(sub_type) = ValueType::try_from(s) {
            return Ok(SubType::Set(sub_type));
        }

        if let Ok(sub_type) = InternalType::try_from(s) {
            return Ok(SubType::Internal(sub_type));
        }
        Err("Invalid SubType")
    }
}
