use colored::*;

use crate::message::{Direction, MessageLike};
use crate::node::Node;
use crate::types::{CommandType, SubType};

pub fn format_dir(dir: &Direction) -> ColoredString {
    match dir {
        Direction::Out => dir.to_string().green(),
        Direction::In => dir.to_string().bright_blue(),
    }
}

pub fn format_cmd(cmd_type: &CommandType, dir: &Direction) -> ColoredString {
    let mut cmd = ColoredString::from(cmd_type.to_string());

    if *cmd_type == CommandType::Unknown {
        cmd.input
            .insert_str(cmd.len() - 1, format!("({})", *cmd_type as u8).as_str());
    }
    match cmd_type {
        CommandType::Set => match dir {
            Direction::Out => cmd.dimmed().bright_green(),
            Direction::In => cmd.bold().bright_blue(),
        }
        CommandType::Req | CommandType::Reqd => cmd.bold().bright_magenta(),
        CommandType::Internal => cmd.bold().bright_red(),
        _ => cmd.bold(),
    }
}

fn format_payload(msg: &impl MessageLike) -> ColoredString {
    let payload = msg.payload_str();
    match payload.as_str() {
        "0" => payload.bright_red(),
        "1" => payload.bright_green(),
        other => other.normal(),
    }
}

pub fn format_subtype(sub_type: &SubType) -> ColoredString {
    let v_index: u8 = (*sub_type).into();
    let v_label = sub_type.to_string();
    let v_type = format!("{v_label}({v_index})").normal();

    if matches!(sub_type, SubType::Internal(_)) {
        return v_type.dimmed()
    }
    v_type
}

pub fn format_message(msg: &impl MessageLike, node: Option<&Node>) -> ColoredString {
    let direction = format_dir(&msg.dir());
    let mut node_id = format!("{:<4}", msg.node_id()).green().bold();
    let mut child_id = format!("{:<4}", msg.child_id()).green().bold();

    if let Some(node) = node {
        if !node.name.is_empty() {
            node_id.input.insert_str(node_id.len(), &node.name);
        }
        if let Some(sensor) = node.child(msg.child_id()) {
            if !sensor.name.is_empty() {
                child_id.input.insert_str(child_id.len(), &sensor.name);
            }
        }
    }

    let cmd = format_cmd(&msg.cmd_type(), &msg.dir());
    let payload = format_payload(msg);
    let v_type = format_subtype(&msg.sub_type());
    let echo = match msg.echo() {
        true => "E".bright_cyan(),
        false => "0".dimmed(),
    };

    if msg.dir() == Direction::In {
        node_id.fgcolor = Some(Color::BrightBlue);
        child_id.fgcolor = Some(Color::BrightBlue);
    }

    let timestamp = msg.time().format("%Y-%m-%d %_H:%M:%S.%3f").to_string();
    let message = format!("{cmd:<7} {node_id:<29} {child_id:<29} {echo} {v_type:<23}");
    let output = format!("{timestamp} {message} {direction} {payload}");
    return output.into();
}
