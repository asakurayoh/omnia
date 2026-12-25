//! What the properties of a type require of each other, like a title or a series, or a volume once there is a series.
//! `resources/js/lib/type-rules.ts` applies the same rules in the browser; both are tested against
//! `tests/fixtures/type-rules.json`.

use std::collections::{HashMap, HashSet};
use std::iter;

use laravel::db;
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{NamedProperty, PropertyKind, PropertyValues, TypeProperty, is_empty};
use crate::support::messages::with_params;

/// One rule, whose properties are named by id, which stays the same when they're renamed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "rule", rename_all = "snake_case")]
pub enum TypeRule {
    /// One or more of them have a value.
    AtLeastOne { properties: Vec<Ulid> },
    /// They have a value when `property` meets a condition.
    RequiredWhen {
        property: Ulid,
        is: RuleCondition,
        properties: Vec<Ulid>,
    },
    /// No more than one of them has a value.
    AtMostOne { properties: Vec<Ulid> },
    /// The first of two numbers isn't above the second.
    InOrder { properties: Vec<Ulid> },
}

/// What a property has for another one to be required.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RuleCondition {
    #[default]
    Filled,
    Empty,
    /// For a yes/no only, as `No`.
    Yes,
    No,
}

impl RuleCondition {
    /// Whether it makes sense for a property of this kind.
    fn fits(self, kind: PropertyKind) -> bool {
        match self {
            Self::Filled | Self::Empty => kind.fits_type_rule(),
            Self::Yes | Self::No => kind == PropertyKind::Boolean,
        }
    }

    fn is_met(self, value: Option<&Value>) -> bool {
        match self {
            Self::Filled => is_filled(value),
            Self::Empty => !is_filled(value),
            Self::Yes => value == Some(&Value::Bool(true)),
            Self::No => value == Some(&Value::Bool(false)),
        }
    }

    /// The error of a property without a value while the condition is met.
    fn error(self) -> &'static str {
        match self {
            Self::Filled => "errors.required_when_filled",
            Self::Empty => "errors.required_when_empty",
            Self::Yes => "errors.required_when_yes",
            Self::No => "errors.required_when_no",
        }
    }
}

fn is_filled(value: Option<&Value>) -> bool {
    value.is_some_and(|value| !is_empty(value))
}

impl TypeRule {
    fn properties(&self) -> &[Ulid] {
        match self {
            Self::AtLeastOne { properties }
            | Self::RequiredWhen { properties, .. }
            | Self::AtMostOne { properties }
            | Self::InOrder { properties } => properties,
        }
    }

    fn properties_mut(&mut self) -> &mut Vec<Ulid> {
        match self {
            Self::AtLeastOne { properties }
            | Self::RequiredWhen { properties, .. }
            | Self::AtMostOne { properties }
            | Self::InOrder { properties } => properties,
        }
    }

    /// Whether a property of this kind may be among those of the rule, apart from its condition.
    fn fits(&self, kind: PropertyKind) -> bool {
        match self {
            Self::InOrder { .. } => kind == PropertyKind::Number,
            Self::AtLeastOne { .. } | Self::RequiredWhen { .. } | Self::AtMostOne { .. } => kind.fits_type_rule(),
        }
    }

    /// Why it can't be a rule with the properties that it has, if so.
    fn refused(&self) -> Option<&'static str> {
        let properties = self.properties();
        let is_repeated = properties.iter().collect::<HashSet<_>>().len() < properties.len();

        match self {
            Self::InOrder { .. } if is_repeated || properties.len() != 2 => Some("errors.rule_two_numbers"),
            _ if is_repeated => Some("errors.invalid"),
            Self::AtLeastOne { .. } | Self::AtMostOne { .. } if properties.len() < 2 => {
                Some("errors.rule_two_properties")
            }
            Self::RequiredWhen { .. } if properties.is_empty() => Some("errors.rule_one_property"),
            Self::RequiredWhen { property, .. } if properties.contains(property) => Some("errors.invalid"),
            _ => None,
        }
    }

    /// Whether both ask for the same thing: only the order of two numbers matters.
    fn is_same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::AtLeastOne { properties }, Self::AtLeastOne { properties: others })
            | (Self::AtMostOne { properties }, Self::AtMostOne { properties: others }) => are_same(properties, others),
            (
                Self::RequiredWhen {
                    property,
                    is,
                    properties,
                },
                Self::RequiredWhen {
                    property: other_property,
                    is: other_is,
                    properties: others,
                },
            ) => property == other_property && is == other_is && are_same(properties, others),
            _ => self == other,
        }
    }

    /// Whether the values break it, by property.
    fn is_broken<'a>(&self, value_of: impl Fn(Ulid) -> Option<&'a Value>) -> bool {
        let filled = |properties: &[Ulid]| {
            properties
                .iter()
                .filter(|property| is_filled(value_of(**property)))
                .count()
        };

        match self {
            Self::AtLeastOne { properties } => filled(properties) == 0,
            Self::RequiredWhen {
                property,
                is,
                properties,
            } => is.is_met(value_of(*property)) && filled(properties) < properties.len(),
            Self::AtMostOne { properties } => filled(properties) > 1,
            Self::InOrder { properties } => {
                let number = |property: Option<&Ulid>| value_of(*property?)?.as_i64();

                number(properties.first())
                    .zip(number(properties.get(1)))
                    .is_some_and(|(first, second)| first > second)
            }
        }
    }
}

/// Whether both lists, where nothing is twice, have the same properties in any order.
fn are_same(properties: &[Ulid], others: &[Ulid]) -> bool {
    properties.iter().collect::<HashSet<_>>() == others.iter().collect()
}

/// The rules of a type, in the order that its administrator added them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, db::Json)]
#[serde(transparent)]
pub struct TypeRules(Vec<TypeRule>);

impl TypeRules {
    /// The rules that a form sends, with their slugs replaced by the ids of the type's `properties`; `None` without any.
    /// Each must have enough properties, of a kind that fits, and no two can ask for the same thing.
    pub fn resolve(rules: Vec<TypeRuleFields>, properties: &[NamedProperty<'_>]) -> laravel::Result<Option<Self>> {
        let mut errors = InvalidInput::new();
        let mut resolved: Vec<TypeRule> = Vec::with_capacity(rules.len());
        for (index, fields) in rules.into_iter().enumerate() {
            let path = format!("validation.{index}");
            match fields.resolve(properties) {
                Ok(rule) if resolved.iter().any(|other| other.is_same(&rule)) => {
                    errors.add(path, "errors.rule_exists");
                }
                Ok(rule) => resolved.push(rule),
                Err((field, message)) => {
                    errors.add(format!("{path}.{field}"), message);
                }
            }
        }
        if !errors.is_empty() {
            return Err(errors.into());
        }

        Ok(Self::of(resolved))
    }

    fn of(rules: Vec<TypeRule>) -> Option<Self> {
        (!rules.is_empty()).then_some(Self(rules))
    }

    /// The rules without the properties that aren't among these, or whose kind no longer fits, then without those left
    /// with too few of them, or that ask for the same thing as another; `None` when none is left.
    pub fn keeping(self, properties: &[impl TypeProperty]) -> Option<Self> {
        let kinds: HashMap<Ulid, PropertyKind> = properties
            .iter()
            .map(|property| (property.id(), property.kind()))
            .collect();
        let mut kept: Vec<TypeRule> = Vec::with_capacity(self.0.len());
        for mut rule in self.0 {
            if let TypeRule::RequiredWhen { property, is, .. } = &rule
                && !kinds.get(property).is_some_and(|kind| is.fits(*kind))
            {
                continue;
            }
            let mut fitting = rule.properties().to_vec();
            fitting.retain(|id| kinds.get(id).is_some_and(|kind| rule.fits(*kind)));
            *rule.properties_mut() = fitting;
            if rule.refused().is_none() && !kept.iter().any(|other| other.is_same(&rule)) {
                kept.push(rule);
            }
        }

        Self::of(kept)
    }

    /// The positions of the rules that the `values` of an item or an entity break.
    pub fn broken(&self, values: &PropertyValues) -> impl Iterator<Item = usize> {
        self.0
            .iter()
            .enumerate()
            .filter(|(_, rule)| rule.is_broken(|id| values.get(&id)))
            .map(|(position, _)| position)
    }

    /// The errors of the values that a form sends for `properties`, by field. A required property without a value has
    /// its error already, and one that several rules require has that of the first. The rules that tie several fields
    /// together have theirs on `rules.<position>`.
    pub fn errors<'a>(
        &self,
        properties: &[impl TypeProperty],
        value_of: impl Fn(Ulid) -> Option<&'a Value>,
    ) -> Vec<(String, String)> {
        let label = |id: &Ulid| {
            properties
                .iter()
                .find(|property| property.id() == *id)
                .map_or("", TypeProperty::label)
        };
        let is_required = |id: &Ulid| {
            properties
                .iter()
                .any(|property| property.id() == *id && property.required())
        };
        let mut errors = Vec::new();
        let mut missing = HashSet::new();

        for (position, rule) in self.0.iter().enumerate() {
            if !rule.is_broken(&value_of) {
                continue;
            }
            let message = match rule {
                TypeRule::RequiredWhen {
                    property,
                    is,
                    properties,
                } => {
                    for id in properties {
                        if !is_filled(value_of(*id)) && !is_required(id) && missing.insert(*id) {
                            let message = with_params(is.error(), iter::once(("name", label(property))));
                            errors.push((format!("values.{id}"), message));
                        }
                    }
                    continue;
                }
                TypeRule::AtLeastOne { properties } => {
                    with_params("errors.at_least_one", properties.iter().map(|id| ("any", label(id))))
                }
                TypeRule::AtMostOne { properties } => {
                    with_params("errors.at_most_one", properties.iter().map(|id| ("names", label(id))))
                }
                TypeRule::InOrder { properties } => with_params(
                    "errors.in_order",
                    ["first", "second"].into_iter().zip(properties.iter().map(label)),
                ),
            };
            errors.push((format!("rules.{position}"), message));
        }

        errors
    }
}

/// Which rule a form sends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RuleKind {
    AtLeastOne,
    RequiredWhen,
    AtMostOne,
    InOrder,
}

/// A rule as a form sends it, naming its properties by slug, since those of a new type have no id yet.
#[laravel::input]
pub struct TypeRuleFields {
    #[validate(required.message("errors.invalid"), invalid = "errors.invalid")]
    pub rule: RuleKind,
    #[serde(default)]
    #[validate(max_items(100).message("errors.invalid"))]
    pub properties: Vec<String>,
    /// The property of the condition, for `RuleKind::RequiredWhen` only.
    pub property: Option<String>,
    /// The condition, which is to have a value when it's left out.
    #[serde(default)]
    #[validate(invalid = "errors.invalid")]
    pub is: RuleCondition,
}

impl TypeRuleFields {
    /// The rule, or its error with the field that has it.
    fn resolve(self, properties: &[NamedProperty<'_>]) -> Result<TypeRule, (&'static str, &'static str)> {
        let named = |slug: &str| properties.iter().find(|property| property.slug == slug);
        let mut kinds = Vec::with_capacity(self.properties.len());
        let mut ids = Vec::with_capacity(self.properties.len());
        for slug in &self.properties {
            let property = named(slug).ok_or(("properties", "errors.invalid"))?;
            kinds.push(property.kind);
            ids.push(property.id);
        }

        let rule = match self.rule {
            RuleKind::AtLeastOne => TypeRule::AtLeastOne { properties: ids },
            RuleKind::AtMostOne => TypeRule::AtMostOne { properties: ids },
            RuleKind::InOrder => TypeRule::InOrder { properties: ids },
            RuleKind::RequiredWhen => {
                let slug = self.property.ok_or(("property", "errors.required"))?;
                let property = named(&slug)
                    .filter(|property| self.is.fits(property.kind))
                    .ok_or(("property", "errors.invalid"))?;

                TypeRule::RequiredWhen {
                    property: property.id,
                    is: self.is,
                    properties: ids,
                }
            }
        };
        if !kinds.into_iter().all(|kind| rule.fits(kind)) {
            return Err(("properties", "errors.invalid"));
        }

        rule.refused().map_or(Ok(rule), |message| Err(("properties", message)))
    }
}
