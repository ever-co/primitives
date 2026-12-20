// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    str::FromStr,
};

/// Milliseconds since the Unix epoch, limited to exactly representable wire integers.
pub const MAX_TIMESTAMP: i64 = (1_i64 << 53) - 1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PublicationError {
    InvalidChannel,
    InvalidStatus,
    InvalidTime,
    DuplicateChannel,
    EmptyPatch,
    InvalidMode,
}

impl PublicationError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidChannel => "PUBLICATION_INVALID_CHANNEL",
            Self::InvalidStatus => "PUBLICATION_INVALID_STATUS",
            Self::InvalidTime => "PUBLICATION_INVALID_TIME",
            Self::DuplicateChannel => "PUBLICATION_DUPLICATE_CHANNEL",
            Self::EmptyPatch => "PUBLICATION_EMPTY_PATCH",
            Self::InvalidMode => "PUBLICATION_INVALID_MODE",
        }
    }
}

impl fmt::Display for PublicationError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for PublicationError {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PublicationStatus {
    Draft,
    Active,
    Archived,
}

impl FromStr for PublicationStatus {
    type Err = PublicationError;
    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw {
            "DRAFT" => Ok(Self::Draft),
            "ACTIVE" => Ok(Self::Active),
            "ARCHIVED" => Ok(Self::Archived),
            _ => Err(PublicationError::InvalidStatus),
        }
    }
}

impl PublicationStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "DRAFT",
            Self::Active => "ACTIVE",
            Self::Archived => "ARCHIVED",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PublicationMode {
    Patch,
    Replace,
}

impl FromStr for PublicationMode {
    type Err = PublicationError;
    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw {
            "patch" => Ok(Self::Patch),
            "replace" => Ok(Self::Replace),
            _ => Err(PublicationError::InvalidMode),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ChannelStatus<'a> {
    pub channel_id: &'a str,
    pub status: PublicationStatus,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Publication<'a> {
    pub channel: ChannelStatus<'a>,
    pub published_at: Option<i64>,
    pub unpublished_at: Option<i64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PublicationChange<'a> {
    pub channel: ChannelStatus<'a>,
    pub first_published_at: Option<i64>,
}

#[derive(Debug, Eq, PartialEq)]
pub struct PublicationPlan<'a> {
    pub upserts: Vec<Publication<'a>>,
    pub removed: Vec<&'a str>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ListingDecision {
    ProductDisabled,
    ProductInactive,
    ProductUnpublished,
    VariantUnpublished,
    Listed,
}

impl ListingDecision {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ProductDisabled => "PRODUCT_DISABLED",
            Self::ProductInactive => "PRODUCT_INACTIVE",
            Self::ProductUnpublished => "PRODUCT_UNPUBLISHED",
            Self::VariantUnpublished => "VARIANT_UNPUBLISHED",
            Self::Listed => "LISTED",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ListingInput<'a> {
    pub enabled: bool,
    pub lifecycle_active: bool,
    pub channel_id: &'a str,
    pub product: &'a [ChannelStatus<'a>],
    /// All scoped publication rows for the variant, across every channel.
    pub variant: &'a [ChannelStatus<'a>],
}

fn channel(id: &str) -> Result<(), PublicationError> {
    if id.is_empty() || id.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(PublicationError::InvalidChannel);
    }
    Ok(())
}

fn time(value: i64) -> Result<(), PublicationError> {
    if !(-MAX_TIMESTAMP..=MAX_TIMESTAMP).contains(&value) {
        return Err(PublicationError::InvalidTime);
    }
    Ok(())
}

fn unique<'a>(ids: &mut BTreeSet<&'a str>, id: &'a str) -> Result<(), PublicationError> {
    channel(id)?;
    if !ids.insert(id) {
        return Err(PublicationError::DuplicateChannel);
    }
    Ok(())
}

fn active(rows: &[ChannelStatus<'_>], id: &str) -> Result<bool, PublicationError> {
    let mut ids = BTreeSet::new();
    let mut matched = false;
    for row in rows {
        unique(&mut ids, row.channel_id)?;
        if row.channel_id == id {
            matched = row.status == PublicationStatus::Active;
        }
    }
    Ok(matched)
}

/// The caller resolves the tenant, organization and product before evaluating a listing.
pub fn listing_decision(input: ListingInput<'_>) -> Result<ListingDecision, PublicationError> {
    channel(input.channel_id)?;
    let product = active(input.product, input.channel_id)?;
    let variant = active(input.variant, input.channel_id)?;
    Ok(if !input.enabled {
        ListingDecision::ProductDisabled
    } else if !input.lifecycle_active {
        ListingDecision::ProductInactive
    } else if !product {
        ListingDecision::ProductUnpublished
    } else if !input.variant.is_empty() && !variant {
        ListingDecision::VariantUnpublished
    } else {
        ListingDecision::Listed
    })
}

/// Return a complete write plan, preserving request order and prior removal order.
pub fn plan_publications<'a>(
    current: &[Publication<'a>],
    changes: &[PublicationChange<'a>],
    mode: PublicationMode,
    now: i64,
) -> Result<PublicationPlan<'a>, PublicationError> {
    time(now)?;
    let mut previous = BTreeMap::new();
    for row in current {
        channel(row.channel.channel_id)?;
        if previous
            .insert(row.channel.channel_id, row.published_at)
            .is_some()
        {
            return Err(PublicationError::DuplicateChannel);
        }
        if let Some(value) = row.unpublished_at {
            time(value)?;
        }
        if let Some(value) = row.published_at {
            time(value)?;
        }
    }
    if mode == PublicationMode::Patch && changes.is_empty() {
        return Err(PublicationError::EmptyPatch);
    }
    let mut selected = BTreeSet::new();
    let mut upserts = Vec::with_capacity(changes.len());
    for change in changes {
        let id = change.channel.channel_id;
        unique(&mut selected, id)?;
        if let Some(value) = change.first_published_at {
            time(value)?;
        }
        let first = previous.get(id).copied().flatten();
        let active = change.channel.status == PublicationStatus::Active;
        upserts.push(Publication {
            channel: change.channel,
            published_at: if active {
                first.or(change.first_published_at).or(Some(now))
            } else {
                first
            },
            unpublished_at: (!active).then_some(now),
        });
    }
    let removed = if mode == PublicationMode::Replace {
        current
            .iter()
            .map(|row| row.channel.channel_id)
            .filter(|id| !selected.contains(id))
            .collect()
    } else {
        Vec::new()
    };
    Ok(PublicationPlan { upserts, removed })
}
