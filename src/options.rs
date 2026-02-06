use std::str::FromStr;

use clap::Parser;
use derive_builder::Builder;
use serde::{Deserialize, Serialize};

use crate::{
    message::{Direction, MessageLike},
    types::{CommandType, InternalType, SubType},
};

#[derive(Builder)]
#[builder(build_fn(name = "final_build"))]
#[builder(default, setter(into))]
#[derive(Parser, Debug, Clone, Deserialize, Serialize)]
pub struct Options {
    // Include internal messages
    #[arg(long, default_value_t = false)]
    pub internal: bool,
    // Topic prefix
    #[arg(long, default_value = "mygateway1")]
    pub prefix: String,
    // Exclude message types
    #[builder(field(ty = "Vec<String>", build = "Options::parse_excludes(&self.exclude)"))]
    #[arg(short, long, default_values_t = &[SubType::Internal(InternalType::HeartbeatRequest), SubType::Internal(InternalType::HeartbeatResponse), SubType::Internal(InternalType::Time)])]
    pub exclude: Vec<SubType>,
    // Include echo messages
    #[arg(long, default_value_t = false)]
    pub echo: bool,
}

impl Options {
    pub fn parse_excludes(s: &Vec<String>) -> Vec<SubType> {
        s.into_iter()
            .filter_map(|s| -> Option<SubType> {
                // println!("Exclude string: {}", s);
                return SubType::from_str(s.as_str()).ok();
            })
            .collect()
    }
    pub fn is_ignored(&self, msg: &impl MessageLike) -> bool {
        if self.exclude.contains(&msg.sub_type()) {
            return true;
        }
        if !self.internal && msg.cmd_type() == CommandType::Internal {
            return true;
        }
        if !self.echo && msg.echo() && msg.dir() == Direction::Out {
            return true;
        }
        false
    }
}

impl Default for Options {
    fn default() -> Self {
        Self::parse_from::<_, &str>([])
    }
}
