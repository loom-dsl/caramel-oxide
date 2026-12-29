// Copyright (C) 2026 Petar Djukic
// SPDX-License-Identifier: GPL-3.0-only
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, version 3 of the License.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.

//! Transports and rate limits, which a channel (R-APP-010) and an action's
//! `action_channels` entry (R-PROF-005) write the same way.

use crate::finding::Statement;

use super::located::Located;
use super::read::{Fields, Reader};

/// How a rate limit's unit is written: items per second.
const PER_SECOND: &str = "/s";

/// The transports an action or a channel names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transport {
    /// In the engine's process, an action's local transport.
    Function,
    /// A child process or child agent, an action's local transport.
    Process,
    /// HTTP, a network transport.
    Rest,
    /// WebSocket, a network transport.
    Ws,
    /// UDP, a network transport.
    Udp,
}

/// The network transports, which a channel and a network action name.
pub(super) const NETWORK: [(&str, Transport); 3] = [
    ("rest", Transport::Rest),
    ("ws", Transport::Ws),
    ("udp", Transport::Udp),
];

/// Every transport an action names.
pub(super) const ACTION: [(&str, Transport); 5] = [
    ("function", Transport::Function),
    ("process", Transport::Process),
    ("rest", Transport::Rest),
    ("ws", Transport::Ws),
    ("udp", Transport::Udp),
];

impl Transport {
    /// Reports whether the transport crosses the network.
    #[must_use]
    pub fn is_network(self) -> bool {
        matches!(self, Self::Rest | Self::Ws | Self::Udp)
    }
}

/// Reads `policy.rate_limit`, a positive integer followed by `/s`, as items
/// per second.
pub(super) fn rate_limit(
    reader: &mut Reader,
    fields: &Fields<'_>,
    statement: Statement,
) -> Option<Located<u64>> {
    let field = fields.get("policy")?;
    let policy = reader.fields(field.value, &field.path, statement, "`policy`")?;
    let text = reader.text_at(&policy, "rate_limit", statement)?;
    let rate = text
        .value
        .strip_suffix(PER_SECOND)
        .filter(|digits| !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|digits| digits.parse::<u64>().ok())
        .filter(|rate| *rate > 0);
    if rate.is_none() {
        let message = format!(
            "`rate_limit` is `{}`, not a positive integer followed by `/s`",
            text.value
        );
        reader.refuse(statement, text.span, &text.node, message);
    }
    rate.map(|rate| text.with(rate))
}
