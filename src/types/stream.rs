use num_derive::FromPrimitive;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Copy, Clone, PartialEq, FromPrimitive, Serialize, Deserialize, Hash, Eq)]
#[repr(u8)]
pub enum StreamType {
    #[default]
    FConfigRequest,
    FConfigResponse,
    FRequest,
    FResponse,
}

pub const LABEL: &'static [&'static str] = &[
    "FConfigRequest",
    "FConfigResponse",
    "FRequest",
    "FResponse",
];
