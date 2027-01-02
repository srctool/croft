// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Plugin API v0 types, generated from `schema/api/*.json` by `tools/codegen`.
//! Do not edit: run `cargo run -p croft-codegen` and commit the result. CI fails when
//! this file is stale.

#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
#![allow(unused_imports, dead_code, unreachable_pub)]

///The payload of the topic `<farmhand id>.agent.command` (srctool.farmhand.agent.command), published by Farmhand, not by the host, for a sprout that wants to mirror an agent's own shell commands read only (Tend's agent tab). A sprout subscribes to it with events.subscribe and declares nothing to publish. Farmhand may extend the payload; a subscriber ignores fields it doesn't know.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AgentCommandPayload {
    ///The agent that ran the command.
    pub agent: AgentCommandPayloadAgent,
    ///The chat it ran in, when known.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chat: ::std::option::Option<McpChat>,
    ///The command line as the agent ran it.
    pub command: ::std::string::String,
    ///A croft:// address of the folder it ran in, when it is in a project.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd: ::std::option::Option<::std::string::String>,
    ///The output so far, as text; absent until there is some.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub output: ::std::option::Option<::std::string::String>,
}
///The agent that ran the command.
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct AgentCommandPayloadAgent(::std::string::String);
impl ::std::ops::Deref for AgentCommandPayloadAgent {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<AgentCommandPayloadAgent> for ::std::string::String {
    fn from(value: AgentCommandPayloadAgent) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for AgentCommandPayloadAgent {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for AgentCommandPayloadAgent {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for AgentCommandPayloadAgent {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for AgentCommandPayloadAgent {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///Binary data sent as text.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Bytes {
    pub data: ::std::string::String,
    pub encoding: Encoding,
}
///`ClipboardItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ClipboardItem {
    ///The content: text for text types.
    pub data: ::std::string::String,
    ///A MIME type; text/plain at first.
    #[serde(rename = "type")]
    pub type_: ClipboardItemType,
}
///A MIME type; text/plain at first.
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ClipboardItemType(::std::string::String);
impl ::std::ops::Deref for ClipboardItemType {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ClipboardItemType> for ::std::string::String {
    fn from(value: ClipboardItemType) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ClipboardItemType {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ClipboardItemType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ClipboardItemType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ClipboardItemType {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`ClipboardReadParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ClipboardReadParams {
    ///The MIME types wanted, in order of preference.
    pub types: ::std::vec::Vec<ClipboardReadParamsTypesItem>,
}
///`ClipboardReadParamsTypesItem`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ClipboardReadParamsTypesItem(::std::string::String);
impl ::std::ops::Deref for ClipboardReadParamsTypesItem {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ClipboardReadParamsTypesItem> for ::std::string::String {
    fn from(value: ClipboardReadParamsTypesItem) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ClipboardReadParamsTypesItem {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ClipboardReadParamsTypesItem {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ClipboardReadParamsTypesItem {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ClipboardReadParamsTypesItem {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`ClipboardReadResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ClipboardReadResult {
    ///The content for the wanted types that the clipboard holds; empty when none.
    pub items: ::std::vec::Vec<ClipboardItem>,
}
///`ClipboardWriteParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ClipboardWriteParams {
    pub items: ::std::vec::Vec<ClipboardItem>,
}
///`CommandsExecuteParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CommandsExecuteParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub args: ::std::option::Option<Json>,
    pub id: CommandsExecuteParamsId,
}
///`CommandsExecuteParamsId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct CommandsExecuteParamsId(::std::string::String);
impl ::std::ops::Deref for CommandsExecuteParamsId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<CommandsExecuteParamsId> for ::std::string::String {
    fn from(value: CommandsExecuteParamsId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for CommandsExecuteParamsId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for CommandsExecuteParamsId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CommandsExecuteParamsId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for CommandsExecuteParamsId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`CommandsRegisterParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CommandsRegisterParams {
    pub id: CommandsRegisterParamsId,
    pub title: ::std::string::String,
}
///`CommandsRegisterParamsId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct CommandsRegisterParamsId(::std::string::String);
impl ::std::ops::Deref for CommandsRegisterParamsId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<CommandsRegisterParamsId> for ::std::string::String {
    fn from(value: CommandsRegisterParamsId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for CommandsRegisterParamsId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for CommandsRegisterParamsId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CommandsRegisterParamsId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for CommandsRegisterParamsId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///Whether the command's menu item shows a check mark. Only for a command of the calling sprout whose `[[contributes.menus]]` entry has `toggle = true`; the host keeps it until the sprout changes it or stops.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CommandsSetCheckedParams {
    pub checked: bool,
    pub id: CommandsSetCheckedParamsId,
}
///`CommandsSetCheckedParamsId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct CommandsSetCheckedParamsId(::std::string::String);
impl ::std::ops::Deref for CommandsSetCheckedParamsId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<CommandsSetCheckedParamsId> for ::std::string::String {
    fn from(value: CommandsSetCheckedParamsId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for CommandsSetCheckedParamsId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for CommandsSetCheckedParamsId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CommandsSetCheckedParamsId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for CommandsSetCheckedParamsId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`CompanionsViewParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CompanionsViewParams {
    #[serde(rename = "viewId")]
    pub view_id: CompanionsViewParamsViewId,
}
///`CompanionsViewParamsViewId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct CompanionsViewParamsViewId(::std::string::String);
impl ::std::ops::Deref for CompanionsViewParamsViewId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<CompanionsViewParamsViewId> for ::std::string::String {
    fn from(value: CompanionsViewParamsViewId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for CompanionsViewParamsViewId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for CompanionsViewParamsViewId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CompanionsViewParamsViewId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for CompanionsViewParamsViewId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///Generated by tools/codegen from schema/api/*.json. Do not edit.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct CroftPluginApiV0(pub ::serde_json::Value);
impl ::std::ops::Deref for CroftPluginApiV0 {
    type Target = ::serde_json::Value;
    fn deref(&self) -> &::serde_json::Value {
        &self.0
    }
}
impl ::std::convert::From<CroftPluginApiV0> for ::serde_json::Value {
    fn from(value: CroftPluginApiV0) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Value> for CroftPluginApiV0 {
    fn from(value: ::serde_json::Value) -> Self {
        Self(value)
    }
}
///A device id; local unless a remote project (ADR-58).
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct DeviceId(::std::string::String);
impl ::std::ops::Deref for DeviceId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<DeviceId> for ::std::string::String {
    fn from(value: DeviceId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for DeviceId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for DeviceId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for DeviceId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for DeviceId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///How a string stands for bytes: utf8 text or base64.
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum Encoding {
    #[serde(rename = "utf8")]
    Utf8,
    #[serde(rename = "base64")]
    Base64,
}
impl ::std::fmt::Display for Encoding {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Utf8 => f.write_str("utf8"),
            Self::Base64 => f.write_str("base64"),
        }
    }
}
impl ::std::str::FromStr for Encoding {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "utf8" => Ok(Self::Utf8),
            "base64" => Ok(Self::Base64),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for Encoding {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for Encoding {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`EventsEventParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct EventsEventParams {
    pub payload: Json,
    pub topic: EventsEventParamsTopic,
}
///`EventsEventParamsTopic`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct EventsEventParamsTopic(::std::string::String);
impl ::std::ops::Deref for EventsEventParamsTopic {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<EventsEventParamsTopic> for ::std::string::String {
    fn from(value: EventsEventParamsTopic) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for EventsEventParamsTopic {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for EventsEventParamsTopic {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for EventsEventParamsTopic {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for EventsEventParamsTopic {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`EventsFieldPayload`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct EventsFieldPayload {
    #[serde(rename = "fieldId")]
    pub field_id: FieldId,
}
///`EventsFsChangedPayload`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct EventsFsChangedPayload {
    pub kind: EventsFsChangedPayloadKind,
    pub paths: ::std::vec::Vec<Uri>,
    pub root: Uri,
}
///`EventsFsChangedPayloadKind`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum EventsFsChangedPayloadKind {
    #[serde(rename = "created")]
    Created,
    #[serde(rename = "modified")]
    Modified,
    #[serde(rename = "removed")]
    Removed,
    #[serde(rename = "renamed")]
    Renamed,
}
impl ::std::fmt::Display for EventsFsChangedPayloadKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Created => f.write_str("created"),
            Self::Modified => f.write_str("modified"),
            Self::Removed => f.write_str("removed"),
            Self::Renamed => f.write_str("renamed"),
        }
    }
}
impl ::std::str::FromStr for EventsFsChangedPayloadKind {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "created" => Ok(Self::Created),
            "modified" => Ok(Self::Modified),
            "removed" => Ok(Self::Removed),
            "renamed" => Ok(Self::Renamed),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for EventsFsChangedPayloadKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for EventsFsChangedPayloadKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///After an overflow or a wake: forget what you know under root and read it again.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct EventsFsRescanPayload {
    pub root: Uri,
}
///`EventsKeymapPayload`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct EventsKeymapPayload {
    ///Command id to its keys, for the sprout's commands.
    pub bindings: ::std::collections::HashMap<
        ::std::string::String,
        ::std::vec::Vec<::std::string::String>,
    >,
}
///The sprout's sidecar started again after an earlier process in this run ended, so whatever the sprout kept in the sidecar's memory (an open repository) is gone: open it again from the state you saved. Sent to the sprout's views that subscribed, after the new process is up; the first start of a run is not a restart. `after` is why the earlier process ended: it was stopped for being idle, it died, or it was restarted or turned off and on again.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct EventsSidecarRestartedPayload {
    pub after: EventsSidecarRestartedPayloadAfter,
    #[serde(rename = "sproutId")]
    pub sprout_id: SproutId,
}
///`EventsSidecarRestartedPayloadAfter`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum EventsSidecarRestartedPayloadAfter {
    #[serde(rename = "idle")]
    Idle,
    #[serde(rename = "crash")]
    Crash,
    #[serde(rename = "restart")]
    Restart,
}
impl ::std::fmt::Display for EventsSidecarRestartedPayloadAfter {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Idle => f.write_str("idle"),
            Self::Crash => f.write_str("crash"),
            Self::Restart => f.write_str("restart"),
        }
    }
}
impl ::std::str::FromStr for EventsSidecarRestartedPayloadAfter {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "idle" => Ok(Self::Idle),
            "crash" => Ok(Self::Crash),
            "restart" => Ok(Self::Restart),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for EventsSidecarRestartedPayloadAfter {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for EventsSidecarRestartedPayloadAfter {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`EventsSproutPayload`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct EventsSproutPayload {
    #[serde(rename = "sproutId")]
    pub sprout_id: SproutId,
}
///`EventsThemePayload`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct EventsThemePayload {
    pub tokens: ::std::collections::HashMap<
        ::std::string::String,
        ::std::string::String,
    >,
}
///`EventsTopicParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct EventsTopicParams {
    pub topic: EventsTopicParamsTopic,
}
///`EventsTopicParamsTopic`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct EventsTopicParamsTopic(::std::string::String);
impl ::std::ops::Deref for EventsTopicParamsTopic {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<EventsTopicParamsTopic> for ::std::string::String {
    fn from(value: EventsTopicParamsTopic) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for EventsTopicParamsTopic {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for EventsTopicParamsTopic {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for EventsTopicParamsTopic {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for EventsTopicParamsTopic {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///A field id.
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct FieldId(::std::string::String);
impl ::std::ops::Deref for FieldId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<FieldId> for ::std::string::String {
    fn from(value: FieldId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for FieldId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for FieldId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for FieldId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for FieldId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`FieldMode`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum FieldMode {
    #[serde(rename = "project")]
    Project,
    #[serde(rename = "general")]
    General,
}
impl ::std::fmt::Display for FieldMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Project => f.write_str("project"),
            Self::General => f.write_str("general"),
        }
    }
}
impl ::std::str::FromStr for FieldMode {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "project" => Ok(Self::Project),
            "general" => Ok(Self::General),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for FieldMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for FieldMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///Deprecated since 0.12.0: a field no longer has a kind, so the host never sends it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FieldsChangedParams {
    pub mode: FieldMode,
}
///The calling sprout's field. `mode` is deprecated: it reads `general` when the sprout declares `needsProject = false`, `project` otherwise.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FieldsCurrentResult {
    pub id: FieldsCurrentResultId,
    pub mode: FieldMode,
    pub name: ::std::string::String,
}
///`FieldsCurrentResultId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct FieldsCurrentResultId(::std::string::String);
impl ::std::ops::Deref for FieldsCurrentResultId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<FieldsCurrentResultId> for ::std::string::String {
    fn from(value: FieldsCurrentResultId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for FieldsCurrentResultId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for FieldsCurrentResultId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for FieldsCurrentResultId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for FieldsCurrentResultId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`FsChangedParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FsChangedParams {
    pub kind: FsChangedParamsKind,
    pub paths: ::std::vec::Vec<Uri>,
    pub root: Uri,
    #[serde(rename = "watchId")]
    pub watch_id: ::std::string::String,
}
///`FsChangedParamsKind`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum FsChangedParamsKind {
    #[serde(rename = "created")]
    Created,
    #[serde(rename = "modified")]
    Modified,
    #[serde(rename = "removed")]
    Removed,
    #[serde(rename = "renamed")]
    Renamed,
}
impl ::std::fmt::Display for FsChangedParamsKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Created => f.write_str("created"),
            Self::Modified => f.write_str("modified"),
            Self::Removed => f.write_str("removed"),
            Self::Renamed => f.write_str("renamed"),
        }
    }
}
impl ::std::str::FromStr for FsChangedParamsKind {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "created" => Ok(Self::Created),
            "modified" => Ok(Self::Modified),
            "removed" => Ok(Self::Removed),
            "renamed" => Ok(Self::Renamed),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for FsChangedParamsKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for FsChangedParamsKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///Copies a file of the calling project into another project the field has open. It needs fs.read, gives the sprout no write access there, and Croft asks the user every time, naming the destination (Allow once or Don't allow: no "always"). -32003 when something is already at the destination; -32000 for a project the field doesn't have open, a path that leaves it, .git or .croft.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FsCopyToParams {
    ///Where the copy goes: a croft:// address in another open project. The folder must exist.
    pub to: Uri,
    ///The file to copy, in the calling project.
    pub uri: Uri,
}
///`FsEntry`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FsEntry {
    pub kind: FsEntryKind,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub size: ::std::option::Option<u64>,
    pub uri: Uri,
}
///`FsEntryKind`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum FsEntryKind {
    #[serde(rename = "file")]
    File,
    #[serde(rename = "dir")]
    Dir,
    #[serde(rename = "symlink")]
    Symlink,
}
impl ::std::fmt::Display for FsEntryKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::File => f.write_str("file"),
            Self::Dir => f.write_str("dir"),
            Self::Symlink => f.write_str("symlink"),
        }
    }
}
impl ::std::str::FromStr for FsEntryKind {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "file" => Ok(Self::File),
            "dir" => Ok(Self::Dir),
            "symlink" => Ok(Self::Symlink),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for FsEntryKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for FsEntryKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///A version asked for with fs.imageUrl (and answered pending) is ready.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FsImageReadyParams {
    pub size: FsImageSize,
    pub uri: Uri,
    pub url: FsImageReadyParamsUrl,
}
///`FsImageReadyParamsUrl`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct FsImageReadyParamsUrl(::std::string::String);
impl ::std::ops::Deref for FsImageReadyParamsUrl {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<FsImageReadyParamsUrl> for ::std::string::String {
    fn from(value: FsImageReadyParamsUrl) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for FsImageReadyParamsUrl {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for FsImageReadyParamsUrl {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for FsImageReadyParamsUrl {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for FsImageReadyParamsUrl {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///grid is 320 px and carousel 1600 px on the long edge. An image already smaller is not enlarged.
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum FsImageSize {
    #[serde(rename = "grid")]
    Grid,
    #[serde(rename = "carousel")]
    Carousel,
}
impl ::std::fmt::Display for FsImageSize {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Grid => f.write_str("grid"),
            Self::Carousel => f.write_str("carousel"),
        }
    }
}
impl ::std::str::FromStr for FsImageSize {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "grid" => Ok(Self::Grid),
            "carousel" => Ok(Self::Carousel),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for FsImageSize {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for FsImageSize {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`FsImageUrlParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FsImageUrlParams {
    pub size: FsImageSize,
    pub uri: Uri,
}
///ready: url is on the sprout's own origin (sprout://<id>/.croft/stream/<token>), for an <img>; the token is as fsStreamUrl's. pending: Croft is making the version in the background (a call for it moves it to the front of the queue) and sends fs.imageReady when it is done. failed: the file isn't a JPEG, PNG or WebP Croft can read, or is too large to decode; the call is not retried until the file changes.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FsImageUrlResult {
    pub state: FsImageUrlResultState,
    ///Present when state is ready.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub url: ::std::option::Option<FsImageUrlResultUrl>,
}
///`FsImageUrlResultState`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum FsImageUrlResultState {
    #[serde(rename = "ready")]
    Ready,
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "failed")]
    Failed,
}
impl ::std::fmt::Display for FsImageUrlResultState {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Ready => f.write_str("ready"),
            Self::Pending => f.write_str("pending"),
            Self::Failed => f.write_str("failed"),
        }
    }
}
impl ::std::str::FromStr for FsImageUrlResultState {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "ready" => Ok(Self::Ready),
            "pending" => Ok(Self::Pending),
            "failed" => Ok(Self::Failed),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for FsImageUrlResultState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for FsImageUrlResultState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///Present when state is ready.
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct FsImageUrlResultUrl(::std::string::String);
impl ::std::ops::Deref for FsImageUrlResultUrl {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<FsImageUrlResultUrl> for ::std::string::String {
    fn from(value: FsImageUrlResultUrl) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for FsImageUrlResultUrl {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for FsImageUrlResultUrl {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for FsImageUrlResultUrl {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for FsImageUrlResultUrl {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`FsListResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FsListResult {
    pub entries: ::std::vec::Vec<FsEntry>,
}
///For sidecars only: a view that calls fs.localPath gets -32000. Needs the fs.direct permission. The path is on the sidecar's own device; a URI that names another device gets -32004 (ADR-64).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FsLocalPathResult {
    ///An OS path on the sidecar's own device.
    pub path: FsLocalPathResultPath,
}
///An OS path on the sidecar's own device.
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct FsLocalPathResultPath(::std::string::String);
impl ::std::ops::Deref for FsLocalPathResultPath {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<FsLocalPathResultPath> for ::std::string::String {
    fn from(value: FsLocalPathResultPath) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for FsLocalPathResultPath {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for FsLocalPathResultPath {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for FsLocalPathResultPath {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for FsLocalPathResultPath {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`FsReadParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FsReadParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub encoding: ::std::option::Option<Encoding>,
    ///Bytes to read; to the end when left out.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub length: ::std::option::Option<u64>,
    ///First byte to read.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub offset: ::std::option::Option<u64>,
    pub uri: Uri,
}
///`FsReadResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FsReadResult {
    pub content: ::std::string::String,
    pub encoding: Encoding,
    ///Size of the whole file in bytes.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub size: ::std::option::Option<u64>,
}
///`FsRenameParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FsRenameParams {
    pub from: Uri,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub overwrite: ::std::option::Option<bool>,
    pub to: Uri,
}
///`FsRescanParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FsRescanParams {
    pub root: Uri,
    #[serde(rename = "watchId")]
    pub watch_id: ::std::string::String,
}
///`FsStat`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FsStat {
    pub kind: FsEntryKind,
    ///Last change, in milliseconds since the Unix epoch.
    #[serde(
        rename = "modifiedMs",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub modified_ms: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub readonly: ::std::option::Option<bool>,
    pub size: u64,
}
///`FsStreamUrlResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FsStreamUrlResult {
    ///A URL on the sprout's own origin (sprout://<id>/.croft/stream/<token>) for a media element; supports Range requests. The token is unguessable, tied to the sprout and to this one file, and expires.
    pub url: ::std::string::String,
}
///`FsUnwatchParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FsUnwatchParams {
    #[serde(rename = "watchId")]
    pub watch_id: FsUnwatchParamsWatchId,
}
///`FsUnwatchParamsWatchId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct FsUnwatchParamsWatchId(::std::string::String);
impl ::std::ops::Deref for FsUnwatchParamsWatchId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<FsUnwatchParamsWatchId> for ::std::string::String {
    fn from(value: FsUnwatchParamsWatchId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for FsUnwatchParamsWatchId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for FsUnwatchParamsWatchId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for FsUnwatchParamsWatchId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for FsUnwatchParamsWatchId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`FsUriParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FsUriParams {
    pub uri: Uri,
}
///`FsWatchParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FsWatchParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub recursive: ::std::option::Option<bool>,
    pub uri: Uri,
}
///`FsWatchResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FsWatchResult {
    #[serde(rename = "watchId")]
    pub watch_id: FsWatchResultWatchId,
}
///`FsWatchResultWatchId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct FsWatchResultWatchId(::std::string::String);
impl ::std::ops::Deref for FsWatchResultWatchId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<FsWatchResultWatchId> for ::std::string::String {
    fn from(value: FsWatchResultWatchId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for FsWatchResultWatchId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for FsWatchResultWatchId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for FsWatchResultWatchId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for FsWatchResultWatchId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///Writes are atomic: the host writes a temporary file and renames it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FsWriteParams {
    pub content: ::std::string::String,
    #[serde(
        rename = "createParents",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub create_parents: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub encoding: ::std::option::Option<Encoding>,
    pub uri: Uri,
}
///`HttpCancelParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct HttpCancelParams {
    pub id: Id,
}
///Header names to values; a repeated header is joined with a comma.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct HttpHeaders(
    pub ::std::collections::HashMap<::std::string::String, ::std::string::String>,
);
impl ::std::ops::Deref for HttpHeaders {
    type Target = ::std::collections::HashMap<
        ::std::string::String,
        ::std::string::String,
    >;
    fn deref(
        &self,
    ) -> &::std::collections::HashMap<::std::string::String, ::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<HttpHeaders>
for ::std::collections::HashMap<::std::string::String, ::std::string::String> {
    fn from(value: HttpHeaders) -> Self {
        value.0
    }
}
impl ::std::convert::From<
    ::std::collections::HashMap<::std::string::String, ::std::string::String>,
> for HttpHeaders {
    fn from(
        value: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    ) -> Self {
        Self(value)
    }
}
///`HttpRequestParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct HttpRequestParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub body: ::std::option::Option<Bytes>,
    #[serde(
        rename = "followRedirects",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub follow_redirects: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub headers: ::std::option::Option<HttpHeaders>,
    pub method: HttpRequestParamsMethod,
    #[serde(
        rename = "timeoutMs",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub timeout_ms: ::std::option::Option<u64>,
    pub url: HttpRequestParamsUrl,
}
///`HttpRequestParamsMethod`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct HttpRequestParamsMethod(::std::string::String);
impl ::std::ops::Deref for HttpRequestParamsMethod {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<HttpRequestParamsMethod> for ::std::string::String {
    fn from(value: HttpRequestParamsMethod) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for HttpRequestParamsMethod {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for HttpRequestParamsMethod {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for HttpRequestParamsMethod {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for HttpRequestParamsMethod {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`HttpRequestParamsUrl`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct HttpRequestParamsUrl(::std::string::String);
impl ::std::ops::Deref for HttpRequestParamsUrl {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<HttpRequestParamsUrl> for ::std::string::String {
    fn from(value: HttpRequestParamsUrl) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for HttpRequestParamsUrl {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for HttpRequestParamsUrl {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for HttpRequestParamsUrl {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for HttpRequestParamsUrl {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`HttpResponse`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct HttpResponse {
    pub body: Bytes,
    #[serde(
        rename = "elapsedMs",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub elapsed_ms: ::std::option::Option<u64>,
    pub headers: HttpHeaders,
    pub status: i64,
    #[serde(
        rename = "statusText",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub status_text: ::std::option::Option<::std::string::String>,
}
///A JSON-RPC request id or a progress token: an integer or a string.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum Id {
    Integer(i64),
    String(::std::string::String),
}
impl ::std::fmt::Display for Id {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Integer(x) => x.fmt(f),
            Self::String(x) => x.fmt(f),
        }
    }
}
impl ::std::convert::From<i64> for Id {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
///`IntegrationsAvailableParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct IntegrationsAvailableParams {
    pub interface: IntegrationsAvailableParamsInterface,
}
///`IntegrationsAvailableParamsInterface`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct IntegrationsAvailableParamsInterface(::std::string::String);
impl ::std::ops::Deref for IntegrationsAvailableParamsInterface {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<IntegrationsAvailableParamsInterface>
for ::std::string::String {
    fn from(value: IntegrationsAvailableParamsInterface) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for IntegrationsAvailableParamsInterface {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for IntegrationsAvailableParamsInterface {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for IntegrationsAvailableParamsInterface {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for IntegrationsAvailableParamsInterface {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`IntegrationsAvailableResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct IntegrationsAvailableResult {
    pub available: bool,
}
///`IntegrationsChangedParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct IntegrationsChangedParams {
    pub available: bool,
    pub interface: ::std::string::String,
}
///`JobsFinishParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct JobsFinishParams {
    ///Why the job failed; left out on success.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    pub token: ::std::string::String,
}
///`JobsStartParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct JobsStartParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cancellable: ::std::option::Option<bool>,
    pub title: ::std::string::String,
}
///`JobsStartResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct JobsStartResult {
    pub token: JobsStartResultToken,
}
///`JobsStartResultToken`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct JobsStartResultToken(::std::string::String);
impl ::std::ops::Deref for JobsStartResultToken {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<JobsStartResultToken> for ::std::string::String {
    fn from(value: JobsStartResultToken) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for JobsStartResultToken {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for JobsStartResultToken {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for JobsStartResultToken {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for JobsStartResultToken {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`JobsTokenParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct JobsTokenParams {
    pub token: JobsTokenParamsToken,
}
///`JobsTokenParamsToken`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct JobsTokenParamsToken(::std::string::String);
impl ::std::ops::Deref for JobsTokenParamsToken {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<JobsTokenParamsToken> for ::std::string::String {
    fn from(value: JobsTokenParamsToken) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for JobsTokenParamsToken {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for JobsTokenParamsToken {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for JobsTokenParamsToken {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for JobsTokenParamsToken {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`JobsUpdateParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct JobsUpdateParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub fraction: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    pub token: ::std::string::String,
}
///Any JSON value.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Json(pub ::serde_json::Value);
impl ::std::ops::Deref for Json {
    type Target = ::serde_json::Value;
    fn deref(&self) -> &::serde_json::Value {
        &self.0
    }
}
impl ::std::convert::From<Json> for ::serde_json::Value {
    fn from(value: Json) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Value> for Json {
    fn from(value: ::serde_json::Value) -> Self {
        Self(value)
    }
}
///`LifecycleRestoreStateParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LifecycleRestoreStateParams {
    pub state: Json,
}
///`LifecycleSaveStateResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LifecycleSaveStateResult {
    pub state: Json,
}
///`McpCallParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpCallParams {
    ///Who is calling. Always sent by a host that has it; absent from an older host.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub caller: ::std::option::Option<McpCaller>,
    pub input: Json,
    pub tool: McpCallParamsTool,
}
///`McpCallParamsTool`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct McpCallParamsTool(::std::string::String);
impl ::std::ops::Deref for McpCallParamsTool {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<McpCallParamsTool> for ::std::string::String {
    fn from(value: McpCallParamsTool) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for McpCallParamsTool {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for McpCallParamsTool {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for McpCallParamsTool {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for McpCallParamsTool {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`McpCallResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpCallResult {
    #[serde(rename = "isError", skip_serializing_if = "::std::option::Option::is_none")]
    pub is_error: ::std::option::Option<bool>,
    pub output: Json,
}
///`McpCaller`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpCaller {
    ///The agent's name, as its MCP client gave it.
    pub agent: McpCallerAgent,
    ///The chat the call comes from, only when the agent's client said it (in the tools/call request's _meta["croft/chat"] as { id, title? }). Never guessed.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chat: ::std::option::Option<McpChat>,
}
///The agent's name, as its MCP client gave it.
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct McpCallerAgent(::std::string::String);
impl ::std::ops::Deref for McpCallerAgent {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<McpCallerAgent> for ::std::string::String {
    fn from(value: McpCallerAgent) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for McpCallerAgent {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for McpCallerAgent {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for McpCallerAgent {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for McpCallerAgent {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`McpChat`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpChat {
    pub id: McpChatId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub title: ::std::option::Option<::std::string::String>,
}
///`McpChatId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct McpChatId(::std::string::String);
impl ::std::ops::Deref for McpChatId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<McpChatId> for ::std::string::String {
    fn from(value: McpChatId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for McpChatId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for McpChatId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for McpChatId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for McpChatId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///The result of a method that returns nothing.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Null(pub ());
impl ::std::ops::Deref for Null {
    type Target = ();
    fn deref(&self) -> &() {
        &self.0
    }
}
impl ::std::convert::From<Null> for () {
    fn from(value: Null) -> Self {
        value.0
    }
}
impl ::std::convert::From<()> for Null {
    fn from(value: ()) -> Self {
        Self(value)
    }
}
///The host asks the sprout chosen as opener to show these resources. It activates and focuses the sprout, applies the layout, holds the request until the sprout's initialized, and sends it to the view the opener names (ADR-67).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct OpenersHandleParams {
    ///The workbench layout to apply first (ADR-68).
    #[serde(rename = "layoutId", skip_serializing_if = "::std::option::Option::is_none")]
    pub layout_id: ::std::option::Option<::std::string::String>,
    ///The id of the opener the manifest declares.
    #[serde(rename = "openerId")]
    pub opener_id: OpenersHandleParamsOpenerId,
    pub reason: OpenersHandleParamsReason,
    pub uris: ::std::vec::Vec<Uri>,
    ///The view that receives it, from the opener's view key.
    #[serde(rename = "viewId", skip_serializing_if = "::std::option::Option::is_none")]
    pub view_id: ::std::option::Option<::std::string::String>,
}
///The id of the opener the manifest declares.
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct OpenersHandleParamsOpenerId(::std::string::String);
impl ::std::ops::Deref for OpenersHandleParamsOpenerId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<OpenersHandleParamsOpenerId> for ::std::string::String {
    fn from(value: OpenersHandleParamsOpenerId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for OpenersHandleParamsOpenerId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for OpenersHandleParamsOpenerId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for OpenersHandleParamsOpenerId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for OpenersHandleParamsOpenerId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`OpenersHandleParamsReason`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum OpenersHandleParamsReason {
    #[serde(rename = "open")]
    Open,
    #[serde(rename = "systemAction")]
    SystemAction,
    #[serde(rename = "drop")]
    Drop,
}
impl ::std::fmt::Display for OpenersHandleParamsReason {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Open => f.write_str("open"),
            Self::SystemAction => f.write_str("systemAction"),
            Self::Drop => f.write_str("drop"),
        }
    }
}
impl ::std::str::FromStr for OpenersHandleParamsReason {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "open" => Ok(Self::Open),
            "systemAction" => Ok(Self::SystemAction),
            "drop" => Ok(Self::Drop),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for OpenersHandleParamsReason {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for OpenersHandleParamsReason {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`OpenersHandleResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct OpenersHandleResult {
    ///false makes the host try the next opener and show a notice.
    pub handled: bool,
}
///`OpenersOpenParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct OpenersOpenParams {
    #[serde(
        rename = "preferSprout",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub prefer_sprout: ::std::option::Option<SproutId>,
    ///sprout (the default): the sprout that is the opener. system: the OS's default app; needs the system.open permission, and executable and script types always ask again. ask: the host's Open With picker.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub target: ::std::option::Option<OpenersOpenParamsTarget>,
    pub uri: Uri,
}
///sprout (the default): the sprout that is the opener. system: the OS's default app; needs the system.open permission, and executable and script types always ask again. ask: the host's Open With picker.
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum OpenersOpenParamsTarget {
    #[serde(rename = "sprout")]
    Sprout,
    #[serde(rename = "system")]
    System,
    #[serde(rename = "ask")]
    Ask,
}
impl ::std::fmt::Display for OpenersOpenParamsTarget {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Sprout => f.write_str("sprout"),
            Self::System => f.write_str("system"),
            Self::Ask => f.write_str("ask"),
        }
    }
}
impl ::std::str::FromStr for OpenersOpenParamsTarget {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "sprout" => Ok(Self::Sprout),
            "system" => Ok(Self::System),
            "ask" => Ok(Self::Ask),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for OpenersOpenParamsTarget {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for OpenersOpenParamsTarget {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`OpenersOpenResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct OpenersOpenResult {
    pub opened: bool,
    #[serde(rename = "sproutId", skip_serializing_if = "::std::option::Option::is_none")]
    pub sprout_id: ::std::option::Option<SproutId>,
}
///`PartsListItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PartsListItem {
    pub id: PartsListItemId,
    pub on: bool,
    ///A required part is always on.
    pub required: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub title: ::std::option::Option<::std::string::String>,
}
///`PartsListItemId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct PartsListItemId(::std::string::String);
impl ::std::ops::Deref for PartsListItemId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<PartsListItemId> for ::std::string::String {
    fn from(value: PartsListItemId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for PartsListItemId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for PartsListItemId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for PartsListItemId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for PartsListItemId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///Every part of the calling sprout that works on this system, in the manifest's order.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PartsListResult {
    pub parts: ::std::vec::Vec<PartsListItem>,
}
///Closes the program's input, so one that reads until the end of its input can finish by itself. Safe to repeat; process.write afterwards fails.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProcessCloseStdinParams {
    #[serde(rename = "processId")]
    pub process_id: ::std::string::String,
}
///`ProcessExitParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProcessExitParams {
    ///Exit code; absent when a signal ended the process.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub code: ::std::option::Option<i64>,
    #[serde(rename = "processId")]
    pub process_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub signal: ::std::option::Option<::std::string::String>,
}
///`ProcessKillParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProcessKillParams {
    #[serde(rename = "processId")]
    pub process_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub signal: ::std::option::Option<ProcessKillParamsSignal>,
}
///`ProcessKillParamsSignal`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ProcessKillParamsSignal {
    #[serde(rename = "term")]
    Term,
    #[serde(rename = "kill")]
    Kill,
    #[serde(rename = "int")]
    Int,
}
impl ::std::fmt::Display for ProcessKillParamsSignal {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Term => f.write_str("term"),
            Self::Kill => f.write_str("kill"),
            Self::Int => f.write_str("int"),
        }
    }
}
impl ::std::str::FromStr for ProcessKillParamsSignal {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "term" => Ok(Self::Term),
            "kill" => Ok(Self::Kill),
            "int" => Ok(Self::Int),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ProcessKillParamsSignal {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ProcessKillParamsSignal {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ProcessOutputParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProcessOutputParams {
    pub data: ::std::string::String,
    pub encoding: Encoding,
    #[serde(rename = "processId")]
    pub process_id: ::std::string::String,
    pub stream: ProcessOutputParamsStream,
}
///`ProcessOutputParamsStream`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ProcessOutputParamsStream {
    #[serde(rename = "stdout")]
    Stdout,
    #[serde(rename = "stderr")]
    Stderr,
}
impl ::std::fmt::Display for ProcessOutputParamsStream {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Stdout => f.write_str("stdout"),
            Self::Stderr => f.write_str("stderr"),
        }
    }
}
impl ::std::str::FromStr for ProcessOutputParamsStream {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "stdout" => Ok(Self::Stdout),
            "stderr" => Ok(Self::Stderr),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ProcessOutputParamsStream {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ProcessOutputParamsStream {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ProcessSpawnParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProcessSpawnParams {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub args: ::std::vec::Vec<::std::string::String>,
    ///An executable name, resolved by the host. With the manifest permission `process = ["storage"]` it may instead be a relative path under the sprout's storage root, such as bin/ffmpeg: never absolute, never with `..`, and not through a link that leaves storage.
    pub command: ProcessSpawnParamsCommand,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd: ::std::option::Option<Uri>,
    ///An absolute folder on this device, outside the open project. Never together with `cwd`. The user is asked once per folder (Allow once, for this session, or always); a sprout that never gets a yes can't run there.
    #[serde(rename = "cwdPath", skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd_path: ::std::option::Option<ProcessSpawnParamsCwdPath>,
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub env: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
}
///An executable name, resolved by the host. With the manifest permission `process = ["storage"]` it may instead be a relative path under the sprout's storage root, such as bin/ffmpeg: never absolute, never with `..`, and not through a link that leaves storage.
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ProcessSpawnParamsCommand(::std::string::String);
impl ::std::ops::Deref for ProcessSpawnParamsCommand {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ProcessSpawnParamsCommand> for ::std::string::String {
    fn from(value: ProcessSpawnParamsCommand) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ProcessSpawnParamsCommand {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ProcessSpawnParamsCommand {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ProcessSpawnParamsCommand {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ProcessSpawnParamsCommand {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///An absolute folder on this device, outside the open project. Never together with `cwd`. The user is asked once per folder (Allow once, for this session, or always); a sprout that never gets a yes can't run there.
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ProcessSpawnParamsCwdPath(::std::string::String);
impl ::std::ops::Deref for ProcessSpawnParamsCwdPath {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ProcessSpawnParamsCwdPath> for ::std::string::String {
    fn from(value: ProcessSpawnParamsCwdPath) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ProcessSpawnParamsCwdPath {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ProcessSpawnParamsCwdPath {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ProcessSpawnParamsCwdPath {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ProcessSpawnParamsCwdPath {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`ProcessSpawnResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProcessSpawnResult {
    #[serde(rename = "processId")]
    pub process_id: ProcessSpawnResultProcessId,
}
///`ProcessSpawnResultProcessId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ProcessSpawnResultProcessId(::std::string::String);
impl ::std::ops::Deref for ProcessSpawnResultProcessId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ProcessSpawnResultProcessId> for ::std::string::String {
    fn from(value: ProcessSpawnResultProcessId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ProcessSpawnResultProcessId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ProcessSpawnResultProcessId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ProcessSpawnResultProcessId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ProcessSpawnResultProcessId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`ProcessWriteParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProcessWriteParams {
    pub data: ::std::string::String,
    pub encoding: Encoding,
    #[serde(rename = "processId")]
    pub process_id: ::std::string::String,
}
///An open project. The host owns projects; sprouts read them.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Project {
    pub id: ProjectId,
    ///Kinds detected or added, for example rust or git.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub kinds: ::std::vec::Vec<::std::string::String>,
    pub name: ::std::string::String,
}
///A project id.
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ProjectId(::std::string::String);
impl ::std::ops::Deref for ProjectId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ProjectId> for ::std::string::String {
    fn from(value: ProjectId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ProjectId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ProjectId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ProjectId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ProjectId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`ProjectsActiveResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectsActiveResult {
    ///null when no project is open.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub project: ::std::option::Option<Project>,
}
///`ProjectsAddKindParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectsAddKindParams {
    pub kind: ProjectsAddKindParamsKind,
    #[serde(rename = "projectId")]
    pub project_id: ProjectId,
}
///`ProjectsAddKindParamsKind`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ProjectsAddKindParamsKind(::std::string::String);
impl ::std::ops::Deref for ProjectsAddKindParamsKind {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ProjectsAddKindParamsKind> for ::std::string::String {
    fn from(value: ProjectsAddKindParamsKind) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ProjectsAddKindParamsKind {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ProjectsAddKindParamsKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ProjectsAddKindParamsKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ProjectsAddKindParamsKind {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`ProjectsCloseParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ProjectsCloseParams {
    ///A project the calling sprout opened in a general field.
    #[serde(rename = "projectId")]
    pub project_id: ProjectsCloseParamsProjectId,
}
///A project the calling sprout opened in a general field.
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ProjectsCloseParamsProjectId(::std::string::String);
impl ::std::ops::Deref for ProjectsCloseParamsProjectId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ProjectsCloseParamsProjectId> for ::std::string::String {
    fn from(value: ProjectsCloseParamsProjectId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ProjectsCloseParamsProjectId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ProjectsCloseParamsProjectId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ProjectsCloseParamsProjectId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ProjectsCloseParamsProjectId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`ProjectsCloseResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct ProjectsCloseResult {}
///`ProjectsListResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectsListResult {
    pub projects: ::std::vec::Vec<Project>,
}
///`ProjectsOpenParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct ProjectsOpenParams {
    ///A file:// address of a folder on this device. Opening a folder grants access to a place the sprout was not given, so the user is asked once per folder (Allow once, Allow for this session, Always allow). A folder that already is a project of the field needs no question. Required in a project field. In a general field the folder becomes a hidden project of the calling sprout (shown nowhere, seen by no other sprout), and without a uri Croft shows the system folder picker: the user choosing the folder is the consent.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub uri: ::std::option::Option<ProjectsOpenParamsUri>,
}
///A file:// address of a folder on this device. Opening a folder grants access to a place the sprout was not given, so the user is asked once per folder (Allow once, Allow for this session, Always allow). A folder that already is a project of the field needs no question. Required in a project field. In a general field the folder becomes a hidden project of the calling sprout (shown nowhere, seen by no other sprout), and without a uri Croft shows the system folder picker: the user choosing the folder is the consent.
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ProjectsOpenParamsUri(::std::string::String);
impl ::std::ops::Deref for ProjectsOpenParamsUri {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ProjectsOpenParamsUri> for ::std::string::String {
    fn from(value: ProjectsOpenParamsUri) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ProjectsOpenParamsUri {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ProjectsOpenParamsUri {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ProjectsOpenParamsUri {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ProjectsOpenParamsUri {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`ProjectsOpenResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectsOpenResult {
    ///The project now active in the calling window: the folder opened, or the one it already was.
    pub project: Project,
}
///`ProjectsRootsParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectsRootsParams {
    #[serde(rename = "projectId")]
    pub project_id: ProjectId,
}
///`ProjectsRootsResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectsRootsResult {
    pub roots: ::std::vec::Vec<Uri>,
}
///`ProjectsSelectionResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectsSelectionResult {
    pub selection: Selection,
}
///`ProjectsSetSelectionParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectsSetSelectionParams {
    pub selection: Selection,
}
///`ProjectsWorktree`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectsWorktree {
    ///The branch it has checked out; absent when the head is detached.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub branch: ::std::option::Option<::std::string::String>,
    ///True for the worktree the project is.
    pub current: bool,
    ///The commit at its head; absent on a branch with no commit yet.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub head: ::std::option::Option<::std::string::String>,
    ///A file:// address of the worktree's folder on this device, the form projects.open takes.
    pub uri: ProjectsWorktreeUri,
}
///A file:// address of the worktree's folder on this device, the form projects.open takes.
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ProjectsWorktreeUri(::std::string::String);
impl ::std::ops::Deref for ProjectsWorktreeUri {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ProjectsWorktreeUri> for ::std::string::String {
    fn from(value: ProjectsWorktreeUri) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ProjectsWorktreeUri {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ProjectsWorktreeUri {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ProjectsWorktreeUri {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ProjectsWorktreeUri {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`ProjectsWorktreesParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct ProjectsWorktreesParams {
    ///The project to ask about; the active project when left out.
    #[serde(
        rename = "projectId",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub project_id: ::std::option::Option<ProjectId>,
}
///`ProjectsWorktreesResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectsWorktreesResult {
    ///The worktrees of the repository the project is in, the main one first. Empty when the project isn't in a git repository. Read by the host: a sprout gets folders, branches and commits, never the repository's own directory. Needs the same permission as reading the project's files (fs read).
    pub worktrees: ::std::vec::Vec<ProjectsWorktree>,
}
///`ProtocolCancelParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProtocolCancelParams {
    pub id: Id,
}
///`ProtocolInitializeParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProtocolInitializeParams {
    ///The plugin API version the host serves (SemVer).
    #[serde(rename = "apiVersion")]
    pub api_version: ::std::string::String,
    pub device: ProtocolInitializeParamsDevice,
    pub field: ProtocolInitializeParamsField,
    ///BCP 47, for example en or id-ID.
    pub locale: ::std::string::String,
    pub sprout: ProtocolInitializeParamsSprout,
    ///The field's theme tokens: --camo-* names to values.
    pub theme: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
}
///`ProtocolInitializeParamsDevice`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProtocolInitializeParamsDevice {
    pub id: DeviceId,
}
///`ProtocolInitializeParamsField`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProtocolInitializeParamsField {
    pub id: FieldId,
}
///`ProtocolInitializeParamsSprout`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProtocolInitializeParamsSprout {
    pub id: SproutId,
    pub version: ::std::string::String,
}
///`ProtocolInitializeResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ProtocolInitializeResult {
    ///What the sprout offers, for example which optional methods it serves.
    #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
    pub capabilities: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
}
///`ProtocolProgressParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProtocolProgressParams {
    pub token: Id,
    pub value: Json,
}
///`ProvidersAvailableParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProvidersAvailableParams {
    pub interface: ProvidersAvailableParamsInterface,
}
///`ProvidersAvailableParamsInterface`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ProvidersAvailableParamsInterface(::std::string::String);
impl ::std::ops::Deref for ProvidersAvailableParamsInterface {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ProvidersAvailableParamsInterface> for ::std::string::String {
    fn from(value: ProvidersAvailableParamsInterface) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ProvidersAvailableParamsInterface {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ProvidersAvailableParamsInterface {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for ProvidersAvailableParamsInterface {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ProvidersAvailableParamsInterface {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`ProvidersAvailableResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProvidersAvailableResult {
    pub available: bool,
    ///The provided interface version, when available.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub version: ::std::option::Option<::std::string::String>,
}
///`ProvidersCallParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProvidersCallParams {
    ///For example scm or archive.
    pub interface: ProvidersCallParamsInterface,
    pub method: ProvidersCallParamsMethod,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub params: ::std::option::Option<Json>,
}
///For example scm or archive.
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ProvidersCallParamsInterface(::std::string::String);
impl ::std::ops::Deref for ProvidersCallParamsInterface {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ProvidersCallParamsInterface> for ::std::string::String {
    fn from(value: ProvidersCallParamsInterface) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ProvidersCallParamsInterface {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ProvidersCallParamsInterface {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ProvidersCallParamsInterface {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ProvidersCallParamsInterface {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`ProvidersCallParamsMethod`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ProvidersCallParamsMethod(::std::string::String);
impl ::std::ops::Deref for ProvidersCallParamsMethod {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ProvidersCallParamsMethod> for ::std::string::String {
    fn from(value: ProvidersCallParamsMethod) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ProvidersCallParamsMethod {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ProvidersCallParamsMethod {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ProvidersCallParamsMethod {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ProvidersCallParamsMethod {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`ProvidersExtensionsParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ProvidersExtensionsParams {
    ///An interface the calling sprout provides, for example srctool.tend/language@1. A name without a version lists extensions of every version.
    pub interface: ProvidersExtensionsParamsInterface,
}
///An interface the calling sprout provides, for example srctool.tend/language@1. A name without a version lists extensions of every version.
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ProvidersExtensionsParamsInterface(::std::string::String);
impl ::std::ops::Deref for ProvidersExtensionsParamsInterface {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ProvidersExtensionsParamsInterface> for ::std::string::String {
    fn from(value: ProvidersExtensionsParamsInterface) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ProvidersExtensionsParamsInterface {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ProvidersExtensionsParamsInterface {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for ProvidersExtensionsParamsInterface {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ProvidersExtensionsParamsInterface {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`ProvidersExtensionsResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProvidersExtensionsResult {
    ///The extensions (kind = extension) on in the current field whose extends names the interface, by id. Only the provider of the interface may ask; -32000 otherwise.
    pub extensions: ::std::vec::Vec<ProvidersExtensionsResultExtensionsItem>,
}
///`ProvidersExtensionsResultExtensionsItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProvidersExtensionsResultExtensionsItem {
    ///The folder its files are in. Given to the provider's sidecar only; a view never gets an OS path.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub dir: ::std::option::Option<::std::string::String>,
    pub id: ::std::string::String,
    ///The extension's manifest (its id, kind, extends, version and the rest). Data of its own belongs in files in its folder, read through dir.
    pub manifest: Json,
    pub version: ::std::string::String,
}
///`SecretsGetResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SecretsGetResult {
    ///null when there is no such secret.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub value: ::std::option::Option<::std::string::String>,
}
///`SecretsNameParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SecretsNameParams {
    pub name: SecretsNameParamsName,
}
///`SecretsNameParamsName`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct SecretsNameParamsName(::std::string::String);
impl ::std::ops::Deref for SecretsNameParamsName {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<SecretsNameParamsName> for ::std::string::String {
    fn from(value: SecretsNameParamsName) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for SecretsNameParamsName {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for SecretsNameParamsName {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SecretsNameParamsName {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for SecretsNameParamsName {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`SecretsSetParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SecretsSetParams {
    pub name: SecretsSetParamsName,
    pub value: ::std::string::String,
}
///`SecretsSetParamsName`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct SecretsSetParamsName(::std::string::String);
impl ::std::ops::Deref for SecretsSetParamsName {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<SecretsSetParamsName> for ::std::string::String {
    fn from(value: SecretsSetParamsName) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for SecretsSetParamsName {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for SecretsSetParamsName {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SecretsSetParamsName {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for SecretsSetParamsName {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///What is selected in the shared file tree.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Selection {
    #[serde(
        rename = "projectId",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub project_id: ::std::option::Option<ProjectId>,
    pub uris: ::std::vec::Vec<Uri>,
}
///`SettingsChangedParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SettingsChangedParams {
    pub key: ::std::string::String,
    pub value: Json,
}
///`SettingsGetParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SettingsGetParams {
    pub key: SettingsGetParamsKey,
}
///`SettingsGetParamsKey`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct SettingsGetParamsKey(::std::string::String);
impl ::std::ops::Deref for SettingsGetParamsKey {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<SettingsGetParamsKey> for ::std::string::String {
    fn from(value: SettingsGetParamsKey) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for SettingsGetParamsKey {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for SettingsGetParamsKey {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SettingsGetParamsKey {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for SettingsGetParamsKey {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`SettingsGetResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SettingsGetResult {
    pub value: Json,
}
///`SidecarCallParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SidecarCallParams {
    ///The sidecar method, a name the sprout chooses.
    pub method: SidecarCallParamsMethod,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub params: ::std::option::Option<Json>,
}
///The sidecar method, a name the sprout chooses.
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct SidecarCallParamsMethod(::std::string::String);
impl ::std::ops::Deref for SidecarCallParamsMethod {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<SidecarCallParamsMethod> for ::std::string::String {
    fn from(value: SidecarCallParamsMethod) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for SidecarCallParamsMethod {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for SidecarCallParamsMethod {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SidecarCallParamsMethod {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for SidecarCallParamsMethod {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///A sprout id, for example srctool.bloom.
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct SproutId(::std::string::String);
impl ::std::ops::Deref for SproutId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<SproutId> for ::std::string::String {
    fn from(value: SproutId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for SproutId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for SproutId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SproutId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for SproutId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`StoragePathResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct StoragePathResult {
    pub path: StoragePathResultPath,
}
///`StoragePathResultPath`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct StoragePathResultPath(::std::string::String);
impl ::std::ops::Deref for StoragePathResultPath {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<StoragePathResultPath> for ::std::string::String {
    fn from(value: StoragePathResultPath) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for StoragePathResultPath {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for StoragePathResultPath {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for StoragePathResultPath {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for StoragePathResultPath {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`StorageUsageResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct StorageUsageResult {
    #[serde(rename = "cacheBytes")]
    pub cache_bytes: u64,
    #[serde(rename = "dataBytes")]
    pub data_bytes: u64,
}
///`StreamsIdParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct StreamsIdParams {
    #[serde(rename = "streamId")]
    pub stream_id: StreamsIdParamsStreamId,
}
///`StreamsIdParamsStreamId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct StreamsIdParamsStreamId(::std::string::String);
impl ::std::ops::Deref for StreamsIdParamsStreamId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<StreamsIdParamsStreamId> for ::std::string::String {
    fn from(value: StreamsIdParamsStreamId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for StreamsIdParamsStreamId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for StreamsIdParamsStreamId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for StreamsIdParamsStreamId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for StreamsIdParamsStreamId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`StreamsOpenParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct StreamsOpenParams {
    ///What the stream carries, for example thumbnail or video.
    pub kind: StreamsOpenParamsKind,
    ///With uri: the first byte to read. To seek, close the stream and open another at the new offset.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub offset: ::std::option::Option<u64>,
    ///Opens the stream on a file instead: the host fills it from the file, which needs fs.read covering the URI. A sidecar writes to a stream it opened without a uri only.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub uri: ::std::option::Option<Uri>,
}
///What the stream carries, for example thumbnail or video.
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct StreamsOpenParamsKind(::std::string::String);
impl ::std::ops::Deref for StreamsOpenParamsKind {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<StreamsOpenParamsKind> for ::std::string::String {
    fn from(value: StreamsOpenParamsKind) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for StreamsOpenParamsKind {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for StreamsOpenParamsKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for StreamsOpenParamsKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for StreamsOpenParamsKind {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`StreamsOpenResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct StreamsOpenResult {
    #[serde(rename = "streamId")]
    pub stream_id: StreamsOpenResultStreamId,
}
///`StreamsOpenResultStreamId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct StreamsOpenResultStreamId(::std::string::String);
impl ::std::ops::Deref for StreamsOpenResultStreamId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<StreamsOpenResultStreamId> for ::std::string::String {
    fn from(value: StreamsOpenResultStreamId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for StreamsOpenResultStreamId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for StreamsOpenResultStreamId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for StreamsOpenResultStreamId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for StreamsOpenResultStreamId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`StreamsReadParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct StreamsReadParams {
    ///At most this many bytes; 65536 when left out, and never more than 1 MiB.
    #[serde(rename = "maxBytes", skip_serializing_if = "::std::option::Option::is_none")]
    pub max_bytes: ::std::option::Option<::std::num::NonZeroU64>,
    #[serde(rename = "streamId")]
    pub stream_id: StreamsReadParamsStreamId,
}
///`StreamsReadParamsStreamId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct StreamsReadParamsStreamId(::std::string::String);
impl ::std::ops::Deref for StreamsReadParamsStreamId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<StreamsReadParamsStreamId> for ::std::string::String {
    fn from(value: StreamsReadParamsStreamId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for StreamsReadParamsStreamId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for StreamsReadParamsStreamId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for StreamsReadParamsStreamId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for StreamsReadParamsStreamId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`StreamsReadResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct StreamsReadResult {
    ///The next bytes, base64. Empty only when done, or when the wait ran out with the stream still open.
    pub data: ::std::string::String,
    ///The stream is closed (or the file ended) and nothing is left to read.
    pub done: bool,
}
///`StreamsWriteParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct StreamsWriteParams {
    ///A chunk, base64.
    pub data: ::std::string::String,
    #[serde(rename = "streamId")]
    pub stream_id: ::std::string::String,
}
///`SwitchersItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SwitchersItem {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub description: ::std::option::Option<::std::string::String>,
    pub id: SwitchersItemId,
    pub label: ::std::string::String,
}
///`SwitchersItemId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct SwitchersItemId(::std::string::String);
impl ::std::ops::Deref for SwitchersItemId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<SwitchersItemId> for ::std::string::String {
    fn from(value: SwitchersItemId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for SwitchersItemId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for SwitchersItemId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SwitchersItemId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for SwitchersItemId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`SwitchersSetCurrentParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SwitchersSetCurrentParams {
    #[serde(rename = "itemId")]
    pub item_id: SwitchersSetCurrentParamsItemId,
    #[serde(rename = "switcherId")]
    pub switcher_id: SwitchersSetCurrentParamsSwitcherId,
}
///`SwitchersSetCurrentParamsItemId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct SwitchersSetCurrentParamsItemId(::std::string::String);
impl ::std::ops::Deref for SwitchersSetCurrentParamsItemId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<SwitchersSetCurrentParamsItemId> for ::std::string::String {
    fn from(value: SwitchersSetCurrentParamsItemId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for SwitchersSetCurrentParamsItemId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for SwitchersSetCurrentParamsItemId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SwitchersSetCurrentParamsItemId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for SwitchersSetCurrentParamsItemId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`SwitchersSetCurrentParamsSwitcherId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct SwitchersSetCurrentParamsSwitcherId(::std::string::String);
impl ::std::ops::Deref for SwitchersSetCurrentParamsSwitcherId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<SwitchersSetCurrentParamsSwitcherId>
for ::std::string::String {
    fn from(value: SwitchersSetCurrentParamsSwitcherId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for SwitchersSetCurrentParamsSwitcherId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for SwitchersSetCurrentParamsSwitcherId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for SwitchersSetCurrentParamsSwitcherId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for SwitchersSetCurrentParamsSwitcherId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`SwitchersSetItemsParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SwitchersSetItemsParams {
    pub items: ::std::vec::Vec<SwitchersItem>,
    #[serde(rename = "switcherId")]
    pub switcher_id: SwitchersSetItemsParamsSwitcherId,
}
///`SwitchersSetItemsParamsSwitcherId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct SwitchersSetItemsParamsSwitcherId(::std::string::String);
impl ::std::ops::Deref for SwitchersSetItemsParamsSwitcherId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<SwitchersSetItemsParamsSwitcherId> for ::std::string::String {
    fn from(value: SwitchersSetItemsParamsSwitcherId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for SwitchersSetItemsParamsSwitcherId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for SwitchersSetItemsParamsSwitcherId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for SwitchersSetItemsParamsSwitcherId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for SwitchersSetItemsParamsSwitcherId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`TerminalCommand`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct TerminalCommand {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub args: ::std::vec::Vec<::std::string::String>,
    pub program: TerminalCommandProgram,
}
///`TerminalCommandProgram`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct TerminalCommandProgram(::std::string::String);
impl ::std::ops::Deref for TerminalCommandProgram {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<TerminalCommandProgram> for ::std::string::String {
    fn from(value: TerminalCommandProgram) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for TerminalCommandProgram {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for TerminalCommandProgram {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for TerminalCommandProgram {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for TerminalCommandProgram {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`TerminalDataParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TerminalDataParams {
    pub data: ::std::string::String,
    #[serde(rename = "terminalId")]
    pub terminal_id: ::std::string::String,
}
///`TerminalExitParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TerminalExitParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub code: ::std::option::Option<i64>,
    #[serde(rename = "terminalId")]
    pub terminal_id: ::std::string::String,
}
///`TerminalIdParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TerminalIdParams {
    #[serde(rename = "terminalId")]
    pub terminal_id: TerminalIdParamsTerminalId,
}
///`TerminalIdParamsTerminalId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct TerminalIdParamsTerminalId(::std::string::String);
impl ::std::ops::Deref for TerminalIdParamsTerminalId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<TerminalIdParamsTerminalId> for ::std::string::String {
    fn from(value: TerminalIdParamsTerminalId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for TerminalIdParamsTerminalId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for TerminalIdParamsTerminalId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for TerminalIdParamsTerminalId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for TerminalIdParamsTerminalId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`TerminalOpenParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TerminalOpenParams {
    ///A program to run in the terminal in place of a shell; the terminal ends with it and terminal.exit carries its exit code. Allowed as process.spawn allows it: a program on the search path must be named in the sprout's process permission, a path is only a program in the sprout's own storage (process = ["storage"]).
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub command: ::std::option::Option<TerminalCommand>,
    pub cwd: Uri,
    ///Variables added to the terminal's environment. Names that start with CROFT_ (any case) are refused with -32602.
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub env: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    ///The shell to start. Ignored when command is given.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shell: ::std::option::Option<::std::string::String>,
}
///`TerminalOpenResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TerminalOpenResult {
    #[serde(rename = "terminalId")]
    pub terminal_id: TerminalOpenResultTerminalId,
}
///`TerminalOpenResultTerminalId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct TerminalOpenResultTerminalId(::std::string::String);
impl ::std::ops::Deref for TerminalOpenResultTerminalId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<TerminalOpenResultTerminalId> for ::std::string::String {
    fn from(value: TerminalOpenResultTerminalId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for TerminalOpenResultTerminalId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for TerminalOpenResultTerminalId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for TerminalOpenResultTerminalId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for TerminalOpenResultTerminalId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`TerminalResizeParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TerminalResizeParams {
    pub cols: ::std::num::NonZeroU64,
    pub rows: ::std::num::NonZeroU64,
    #[serde(rename = "terminalId")]
    pub terminal_id: ::std::string::String,
}
///`TerminalWriteParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TerminalWriteParams {
    pub data: ::std::string::String,
    #[serde(rename = "terminalId")]
    pub terminal_id: ::std::string::String,
}
///`ToolsEnsureParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ToolsEnsureParams {
    #[serde(rename = "toolId")]
    pub tool_id: ToolsEnsureParamsToolId,
    pub version: ToolsEnsureParamsVersion,
}
///`ToolsEnsureParamsToolId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ToolsEnsureParamsToolId(::std::string::String);
impl ::std::ops::Deref for ToolsEnsureParamsToolId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ToolsEnsureParamsToolId> for ::std::string::String {
    fn from(value: ToolsEnsureParamsToolId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ToolsEnsureParamsToolId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ToolsEnsureParamsToolId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ToolsEnsureParamsToolId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ToolsEnsureParamsToolId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`ToolsEnsureParamsVersion`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ToolsEnsureParamsVersion(::std::string::String);
impl ::std::ops::Deref for ToolsEnsureParamsVersion {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ToolsEnsureParamsVersion> for ::std::string::String {
    fn from(value: ToolsEnsureParamsVersion) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ToolsEnsureParamsVersion {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ToolsEnsureParamsVersion {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ToolsEnsureParamsVersion {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ToolsEnsureParamsVersion {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`ToolsEnsureResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ToolsEnsureResult {
    pub path: ToolsEnsureResultPath,
}
///`ToolsEnsureResultPath`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ToolsEnsureResultPath(::std::string::String);
impl ::std::ops::Deref for ToolsEnsureResultPath {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ToolsEnsureResultPath> for ::std::string::String {
    fn from(value: ToolsEnsureResultPath) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ToolsEnsureResultPath {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ToolsEnsureResultPath {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ToolsEnsureResultPath {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ToolsEnsureResultPath {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///The badge on the sprout's dock icon; both fields left out clears it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct UiBadgeParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub count: ::std::option::Option<u64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub dot: ::std::option::Option<bool>,
}
///`UiConfirmParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UiConfirmParams {
    #[serde(
        rename = "confirmLabel",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub confirm_label: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub destructive: ::std::option::Option<bool>,
    pub message: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub title: ::std::option::Option<::std::string::String>,
}
///`UiConfirmResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UiConfirmResult {
    pub confirmed: bool,
}
///The user pressed Shift twice in a row (two presses within 400 ms, with no other key between) while the sprout was in front but the focus was outside its views, for example in Croft's top bar. Pressed inside a view, the view sees the keys itself and gets no notification.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct UiDoubleShiftParams(
    pub ::serde_json::Map<::std::string::String, ::serde_json::Value>,
);
impl ::std::ops::Deref for UiDoubleShiftParams {
    type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
    fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
        &self.0
    }
}
impl ::std::convert::From<UiDoubleShiftParams>
for ::serde_json::Map<::std::string::String, ::serde_json::Value> {
    fn from(value: UiDoubleShiftParams) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Map<::std::string::String, ::serde_json::Value>>
for UiDoubleShiftParams {
    fn from(
        value: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    ) -> Self {
        Self(value)
    }
}
///The host tells the view that full screen began or ended, including when the user left it with Esc.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UiFullScreenChangedParams {
    pub on: bool,
}
///`UiInputParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UiInputParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub password: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub placeholder: ::std::option::Option<::std::string::String>,
    pub prompt: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub value: ::std::option::Option<::std::string::String>,
}
///`UiInputResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UiInputResult {
    ///null when the user cancelled.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub value: ::std::option::Option<::std::string::String>,
}
///`UiNotifyParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UiNotifyParams {
    pub level: UiNotifyParamsLevel,
    pub message: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub title: ::std::option::Option<::std::string::String>,
}
///`UiNotifyParamsLevel`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum UiNotifyParamsLevel {
    #[serde(rename = "info")]
    Info,
    #[serde(rename = "success")]
    Success,
    #[serde(rename = "warning")]
    Warning,
    #[serde(rename = "error")]
    Error,
}
impl ::std::fmt::Display for UiNotifyParamsLevel {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Info => f.write_str("info"),
            Self::Success => f.write_str("success"),
            Self::Warning => f.write_str("warning"),
            Self::Error => f.write_str("error"),
        }
    }
}
impl ::std::str::FromStr for UiNotifyParamsLevel {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "info" => Ok(Self::Info),
            "success" => Ok(Self::Success),
            "warning" => Ok(Self::Warning),
            "error" => Ok(Self::Error),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for UiNotifyParamsLevel {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UiNotifyParamsLevel {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///Opens, or brings forward, the sprout's tool window `id` (declared in `contributes.windows`) and sends it `params`. One window per id. An id the sprout did not declare fails with -32602. No permission is needed: the window has the sprout's own permissions and nothing more.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UiOpenWindowParams {
    pub id: UiOpenWindowParamsId,
    ///Anything the tool needs to start, up to 64 KiB of JSON; the window's view gets it as `ui.windowParams`.
    #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
    pub params: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
}
///`UiOpenWindowParamsId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct UiOpenWindowParamsId(::std::string::String);
impl ::std::ops::Deref for UiOpenWindowParamsId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<UiOpenWindowParamsId> for ::std::string::String {
    fn from(value: UiOpenWindowParamsId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for UiOpenWindowParamsId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for UiOpenWindowParamsId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 40usize {
            return Err("longer than 40 characters".into());
        }
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UiOpenWindowParamsId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for UiOpenWindowParamsId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`UiPickItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UiPickItem {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub description: ::std::option::Option<::std::string::String>,
    pub id: UiPickItemId,
    pub label: ::std::string::String,
}
///`UiPickItemId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct UiPickItemId(::std::string::String);
impl ::std::ops::Deref for UiPickItemId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<UiPickItemId> for ::std::string::String {
    fn from(value: UiPickItemId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for UiPickItemId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for UiPickItemId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UiPickItemId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for UiPickItemId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///Creates or updates the progress item with this id; done removes it. For work that belongs in the status bar's job list, use jobs.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UiProgressParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub done: ::std::option::Option<bool>,
    ///0 to 1; left out when the length is unknown.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub fraction: ::std::option::Option<f64>,
    pub id: UiProgressParamsId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    pub title: ::std::string::String,
}
///`UiProgressParamsId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct UiProgressParamsId(::std::string::String);
impl ::std::ops::Deref for UiProgressParamsId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<UiProgressParamsId> for ::std::string::String {
    fn from(value: UiProgressParamsId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for UiProgressParamsId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for UiProgressParamsId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UiProgressParamsId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for UiProgressParamsId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`UiQuickPickParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UiQuickPickParams {
    pub items: ::std::vec::Vec<UiPickItem>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub multiple: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub placeholder: ::std::option::Option<::std::string::String>,
}
///`UiQuickPickResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UiQuickPickResult {
    ///The chosen item ids; null when the user dismissed it.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub ids: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
}
///`UiResourceMenuItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UiResourceMenuItem {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub disabled: ::std::option::Option<bool>,
    pub id: UiResourceMenuItemId,
    pub label: ::std::string::String,
}
///`UiResourceMenuItemId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct UiResourceMenuItemId(::std::string::String);
impl ::std::ops::Deref for UiResourceMenuItemId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<UiResourceMenuItemId> for ::std::string::String {
    fn from(value: UiResourceMenuItemId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for UiResourceMenuItemId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for UiResourceMenuItemId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UiResourceMenuItemId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for UiResourceMenuItemId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///Opens the host's resource menu at a point: the sprout's own items, then one standard section the same in every sprout (Reveal, Open With, Copy Path), which runs in the host. A click in host-drawn UI is the user's consent, so the standard items need no extra permission (ADR-67).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UiResourceMenuParams {
    pub at: UiResourceMenuParamsAt,
    ///The sprout's own items, shown above the standard section.
    pub items: ::std::vec::Vec<UiResourceMenuItem>,
    pub uris: ::std::vec::Vec<Uri>,
}
///Where to open the menu, in CSS pixels of the view.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UiResourceMenuParamsAt {
    pub x: f64,
    pub y: f64,
}
///`UiResourceMenuResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct UiResourceMenuResult {
    ///The id of the sprout's own item the user chose; left out when the user chose a standard item or dismissed the menu.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub chosen: ::std::option::Option<::std::string::String>,
}
///Asks the host to enter or leave full screen for this view. Only the focused, visible view may call it; otherwise -32000. The host decides what full screen means on each platform (the window on desktop, hiding the bottom bar on a phone) and draws the way out (Esc and an 'Esc to exit' hint). No permission is needed.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UiSetFullScreenParams {
    pub on: bool,
}
///Replaces the tabs the host draws in the top bar while this sprout is the active one. Only a sprout that declares `contributes.tabs` has them shown; for another the host keeps them unseen. At most 32 tabs with unique ids, titles up to 64 characters, no icons yet; `activeId`, when given, is one of the ids. The host may coalesce quick updates. No permission is needed.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UiSetTabsParams {
    #[serde(rename = "activeId", skip_serializing_if = "::std::option::Option::is_none")]
    pub active_id: ::std::option::Option<UiSetTabsParamsActiveId>,
    pub tabs: ::std::vec::Vec<UiTab>,
}
///`UiSetTabsParamsActiveId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct UiSetTabsParamsActiveId(::std::string::String);
impl ::std::ops::Deref for UiSetTabsParamsActiveId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<UiSetTabsParamsActiveId> for ::std::string::String {
    fn from(value: UiSetTabsParamsActiveId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for UiSetTabsParamsActiveId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for UiSetTabsParamsActiveId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 128usize {
            return Err("longer than 128 characters".into());
        }
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UiSetTabsParamsActiveId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for UiSetTabsParamsActiveId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`UiStatusItemParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UiStatusItemParams {
    ///A command id run when the item is clicked.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub command: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub hidden: ::std::option::Option<bool>,
    pub id: UiStatusItemParamsId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub text: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tooltip: ::std::option::Option<::std::string::String>,
}
///`UiStatusItemParamsId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct UiStatusItemParamsId(::std::string::String);
impl ::std::ops::Deref for UiStatusItemParamsId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<UiStatusItemParamsId> for ::std::string::String {
    fn from(value: UiStatusItemParamsId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for UiStatusItemParamsId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for UiStatusItemParamsId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UiStatusItemParamsId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for UiStatusItemParamsId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///One tab of the strip a sprout sends. `id` is the sprout's own and opaque: it is not a Croft project.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UiTab {
    ///Shows the close button (default true).
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub closable: ::std::option::Option<bool>,
    ///Shows the unsaved mark.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub dirty: ::std::option::Option<bool>,
    pub id: UiTabId,
    pub title: UiTabTitle,
}
///The user chose a tab of the strip, or moved to it with the keyboard.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UiTabActivatedParams {
    pub id: UiTabActivatedParamsId,
}
///`UiTabActivatedParamsId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct UiTabActivatedParamsId(::std::string::String);
impl ::std::ops::Deref for UiTabActivatedParamsId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<UiTabActivatedParamsId> for ::std::string::String {
    fn from(value: UiTabActivatedParamsId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for UiTabActivatedParamsId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for UiTabActivatedParamsId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UiTabActivatedParamsId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for UiTabActivatedParamsId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///The user closed a tab. The strip changes only when the sprout sends the new tabs.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UiTabClosedParams {
    pub id: UiTabClosedParamsId,
}
///`UiTabClosedParamsId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct UiTabClosedParamsId(::std::string::String);
impl ::std::ops::Deref for UiTabClosedParamsId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<UiTabClosedParamsId> for ::std::string::String {
    fn from(value: UiTabClosedParamsId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for UiTabClosedParamsId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for UiTabClosedParamsId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UiTabClosedParamsId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for UiTabClosedParamsId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`UiTabId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct UiTabId(::std::string::String);
impl ::std::ops::Deref for UiTabId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<UiTabId> for ::std::string::String {
    fn from(value: UiTabId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for UiTabId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for UiTabId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 128usize {
            return Err("longer than 128 characters".into());
        }
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UiTabId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for UiTabId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///The user pressed the + button of the strip.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct UiTabRequestedParams(
    pub ::serde_json::Map<::std::string::String, ::serde_json::Value>,
);
impl ::std::ops::Deref for UiTabRequestedParams {
    type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
    fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
        &self.0
    }
}
impl ::std::convert::From<UiTabRequestedParams>
for ::serde_json::Map<::std::string::String, ::serde_json::Value> {
    fn from(value: UiTabRequestedParams) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Map<::std::string::String, ::serde_json::Value>>
for UiTabRequestedParams {
    fn from(
        value: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    ) -> Self {
        Self(value)
    }
}
///`UiTabTitle`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct UiTabTitle(::std::string::String);
impl ::std::ops::Deref for UiTabTitle {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<UiTabTitle> for ::std::string::String {
    fn from(value: UiTabTitle) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for UiTabTitle {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for UiTabTitle {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 64usize {
            return Err("longer than 64 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UiTabTitle {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for UiTabTitle {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///The user, or the host, closed the sprout's tool window `id`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UiWindowClosedParams {
    pub id: UiWindowClosedParamsId,
}
///`UiWindowClosedParamsId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct UiWindowClosedParamsId(::std::string::String);
impl ::std::ops::Deref for UiWindowClosedParamsId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<UiWindowClosedParamsId> for ::std::string::String {
    fn from(value: UiWindowClosedParamsId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for UiWindowClosedParamsId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for UiWindowClosedParamsId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UiWindowClosedParamsId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for UiWindowClosedParamsId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///Sent to the sprout's views when its tool window `id` is opened, or opened again with new params.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UiWindowParamsParams {
    pub id: UiWindowParamsParamsId,
    #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
    pub params: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
}
///`UiWindowParamsParamsId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct UiWindowParamsParamsId(::std::string::String);
impl ::std::ops::Deref for UiWindowParamsParamsId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<UiWindowParamsParamsId> for ::std::string::String {
    fn from(value: UiWindowParamsParamsId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for UiWindowParamsParamsId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for UiWindowParamsParamsId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UiWindowParamsParamsId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for UiWindowParamsParamsId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///A resource address: croft://<device>/<project>/<path>, with the local device implied (ADR-58). Views never see OS paths. An address may end in a query (?review=a.rs&review=b.rs): it is meant for `openers.open`, which hands it to the opener unchanged and finds the file by the path alone; every other call refuses an address with a query.
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct Uri(::std::string::String);
impl ::std::ops::Deref for Uri {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Uri> for ::std::string::String {
    fn from(value: Uri) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for Uri {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for Uri {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for Uri {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for Uri {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`WorkbenchCurrentResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WorkbenchCurrentResult {
    #[serde(rename = "layoutId")]
    pub layout_id: WorkbenchCurrentResultLayoutId,
}
///`WorkbenchCurrentResultLayoutId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct WorkbenchCurrentResultLayoutId(::std::string::String);
impl ::std::ops::Deref for WorkbenchCurrentResultLayoutId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<WorkbenchCurrentResultLayoutId> for ::std::string::String {
    fn from(value: WorkbenchCurrentResultLayoutId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for WorkbenchCurrentResultLayoutId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for WorkbenchCurrentResultLayoutId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for WorkbenchCurrentResultLayoutId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for WorkbenchCurrentResultLayoutId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`WorkbenchLayoutChangedParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WorkbenchLayoutChangedParams {
    #[serde(rename = "layoutId")]
    pub layout_id: WorkbenchLayoutChangedParamsLayoutId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub params: ::std::option::Option<Json>,
}
///`WorkbenchLayoutChangedParamsLayoutId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct WorkbenchLayoutChangedParamsLayoutId(::std::string::String);
impl ::std::ops::Deref for WorkbenchLayoutChangedParamsLayoutId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<WorkbenchLayoutChangedParamsLayoutId>
for ::std::string::String {
    fn from(value: WorkbenchLayoutChangedParamsLayoutId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for WorkbenchLayoutChangedParamsLayoutId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for WorkbenchLayoutChangedParamsLayoutId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for WorkbenchLayoutChangedParamsLayoutId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for WorkbenchLayoutChangedParamsLayoutId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`WorkbenchSetLayoutParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WorkbenchSetLayoutParams {
    #[serde(rename = "layoutId")]
    pub layout_id: WorkbenchSetLayoutParamsLayoutId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub params: ::std::option::Option<Json>,
}
///`WorkbenchSetLayoutParamsLayoutId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct WorkbenchSetLayoutParamsLayoutId(::std::string::String);
impl ::std::ops::Deref for WorkbenchSetLayoutParamsLayoutId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<WorkbenchSetLayoutParamsLayoutId> for ::std::string::String {
    fn from(value: WorkbenchSetLayoutParamsLayoutId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for WorkbenchSetLayoutParamsLayoutId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for WorkbenchSetLayoutParamsLayoutId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for WorkbenchSetLayoutParamsLayoutId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for WorkbenchSetLayoutParamsLayoutId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`WorkbenchSetSideParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WorkbenchSetSideParams {
    pub open: bool,
}
///`WorkbenchSetSideResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WorkbenchSetSideResult {
    pub open: bool,
}
///`WorkbenchSideChangedParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WorkbenchSideChangedParams {
    pub open: bool,
    ///The width the side area has, or has when open, in CSS px.
    pub width: u64,
}
///`WorkbenchSideResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WorkbenchSideResult {
    pub open: bool,
    ///The width the side area has, or has when open, in CSS px.
    pub width: u64,
}
/// Error types.
pub mod error {
    /// Error from a `TryFrom` or `FromStr` implementation.
    pub struct ConversionError(::std::borrow::Cow<'static, str>);
    impl ::std::error::Error for ConversionError {}
    impl ::std::fmt::Display for ConversionError {
        fn fmt(
            &self,
            f: &mut ::std::fmt::Formatter<'_>,
        ) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Display::fmt(&self.0, f)
        }
    }
    impl ::std::fmt::Debug for ConversionError {
        fn fmt(
            &self,
            f: &mut ::std::fmt::Formatter<'_>,
        ) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Debug::fmt(&self.0, f)
        }
    }
    impl From<&'static str> for ConversionError {
        fn from(value: &'static str) -> Self {
            Self(value.into())
        }
    }
    impl From<String> for ConversionError {
        fn from(value: String) -> Self {
            Self(value.into())
        }
    }
}

/// Whether a method expects an answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MethodKind {
    Request,
    Notification,
}

/// Who may send a method.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// A sprout (view or sidecar) calls the host.
    SproutToHost,
    /// The host calls the sprout.
    HostToSprout,
    /// Either side may send it.
    Both,
}

/// One method of the plugin API: its name and the names of its types in this module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MethodInfo {
    pub name: &'static str,
    pub kind: MethodKind,
    pub direction: Direction,
    /// The params type, when the method takes params.
    pub params: Option<&'static str>,
    /// The result type; `None` for a notification.
    pub result: Option<&'static str>,
}

/// A host event topic and the type of its payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TopicInfo {
    pub topic: &'static str,
    pub payload: &'static str,
}

/// Every method of plugin API v0, sorted by name.
pub const METHODS: &[MethodInfo] = &[
    MethodInfo {
        name: "$/cancelRequest",
        kind: MethodKind::Notification,
        direction: Direction::Both,
        params: Some("ProtocolCancelParams"),
        result: None,
    },
    MethodInfo {
        name: "$/progress",
        kind: MethodKind::Notification,
        direction: Direction::Both,
        params: Some("ProtocolProgressParams"),
        result: None,
    },
    MethodInfo {
        name: "clipboard.read",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("ClipboardReadParams"),
        result: Some("ClipboardReadResult"),
    },
    MethodInfo {
        name: "clipboard.write",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("ClipboardWriteParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "commands.execute",
        kind: MethodKind::Request,
        direction: Direction::Both,
        params: Some("CommandsExecuteParams"),
        result: Some("Json"),
    },
    MethodInfo {
        name: "commands.register",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("CommandsRegisterParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "commands.setChecked",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("CommandsSetCheckedParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "companions.dock",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("CompanionsViewParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "companions.hide",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("CompanionsViewParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "companions.openWorkbench",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("CompanionsViewParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "companions.show",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("CompanionsViewParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "events.event",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: Some("EventsEventParams"),
        result: None,
    },
    MethodInfo {
        name: "events.publish",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("EventsEventParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "events.subscribe",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("EventsTopicParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "events.unsubscribe",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("EventsTopicParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "exit",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: None,
        result: None,
    },
    MethodInfo {
        name: "fields.changed",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: Some("FieldsChangedParams"),
        result: None,
    },
    MethodInfo {
        name: "fields.current",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: None,
        result: Some("FieldsCurrentResult"),
    },
    MethodInfo {
        name: "fs.changed",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: Some("FsChangedParams"),
        result: None,
    },
    MethodInfo {
        name: "fs.copyTo",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("FsCopyToParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "fs.delete",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("FsUriParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "fs.imageReady",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: Some("FsImageReadyParams"),
        result: None,
    },
    MethodInfo {
        name: "fs.imageUrl",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("FsImageUrlParams"),
        result: Some("FsImageUrlResult"),
    },
    MethodInfo {
        name: "fs.list",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("FsUriParams"),
        result: Some("FsListResult"),
    },
    MethodInfo {
        name: "fs.localPath",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("FsUriParams"),
        result: Some("FsLocalPathResult"),
    },
    MethodInfo {
        name: "fs.read",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("FsReadParams"),
        result: Some("FsReadResult"),
    },
    MethodInfo {
        name: "fs.rename",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("FsRenameParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "fs.rescan",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: Some("FsRescanParams"),
        result: None,
    },
    MethodInfo {
        name: "fs.reveal",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("FsUriParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "fs.stat",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("FsUriParams"),
        result: Some("FsStat"),
    },
    MethodInfo {
        name: "fs.streamUrl",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("FsUriParams"),
        result: Some("FsStreamUrlResult"),
    },
    MethodInfo {
        name: "fs.unwatch",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("FsUnwatchParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "fs.watch",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("FsWatchParams"),
        result: Some("FsWatchResult"),
    },
    MethodInfo {
        name: "fs.write",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("FsWriteParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "http.cancel",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("HttpCancelParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "http.request",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("HttpRequestParams"),
        result: Some("HttpResponse"),
    },
    MethodInfo {
        name: "initialize",
        kind: MethodKind::Request,
        direction: Direction::HostToSprout,
        params: Some("ProtocolInitializeParams"),
        result: Some("ProtocolInitializeResult"),
    },
    MethodInfo {
        name: "initialized",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: None,
        result: None,
    },
    MethodInfo {
        name: "integrations.available",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("IntegrationsAvailableParams"),
        result: Some("IntegrationsAvailableResult"),
    },
    MethodInfo {
        name: "integrations.changed",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: Some("IntegrationsChangedParams"),
        result: None,
    },
    MethodInfo {
        name: "jobs.cancel",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: Some("JobsTokenParams"),
        result: None,
    },
    MethodInfo {
        name: "jobs.finish",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("JobsFinishParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "jobs.start",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("JobsStartParams"),
        result: Some("JobsStartResult"),
    },
    MethodInfo {
        name: "jobs.update",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("JobsUpdateParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "lifecycle.hidden",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: None,
        result: None,
    },
    MethodInfo {
        name: "lifecycle.restoreState",
        kind: MethodKind::Request,
        direction: Direction::HostToSprout,
        params: Some("LifecycleRestoreStateParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "lifecycle.saveState",
        kind: MethodKind::Request,
        direction: Direction::HostToSprout,
        params: None,
        result: Some("LifecycleSaveStateResult"),
    },
    MethodInfo {
        name: "lifecycle.shown",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: None,
        result: None,
    },
    MethodInfo {
        name: "mcp.call",
        kind: MethodKind::Request,
        direction: Direction::HostToSprout,
        params: Some("McpCallParams"),
        result: Some("McpCallResult"),
    },
    MethodInfo {
        name: "openers.handle",
        kind: MethodKind::Request,
        direction: Direction::HostToSprout,
        params: Some("OpenersHandleParams"),
        result: Some("OpenersHandleResult"),
    },
    MethodInfo {
        name: "openers.open",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("OpenersOpenParams"),
        result: Some("OpenersOpenResult"),
    },
    MethodInfo {
        name: "parts.list",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: None,
        result: Some("PartsListResult"),
    },
    MethodInfo {
        name: "process.closeStdin",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("ProcessCloseStdinParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "process.exit",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: Some("ProcessExitParams"),
        result: None,
    },
    MethodInfo {
        name: "process.kill",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("ProcessKillParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "process.output",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: Some("ProcessOutputParams"),
        result: None,
    },
    MethodInfo {
        name: "process.spawn",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("ProcessSpawnParams"),
        result: Some("ProcessSpawnResult"),
    },
    MethodInfo {
        name: "process.write",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("ProcessWriteParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "projects.active",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: None,
        result: Some("ProjectsActiveResult"),
    },
    MethodInfo {
        name: "projects.addKind",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("ProjectsAddKindParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "projects.close",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("ProjectsCloseParams"),
        result: Some("ProjectsCloseResult"),
    },
    MethodInfo {
        name: "projects.list",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: None,
        result: Some("ProjectsListResult"),
    },
    MethodInfo {
        name: "projects.open",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("ProjectsOpenParams"),
        result: Some("ProjectsOpenResult"),
    },
    MethodInfo {
        name: "projects.roots",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("ProjectsRootsParams"),
        result: Some("ProjectsRootsResult"),
    },
    MethodInfo {
        name: "projects.selection",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: None,
        result: Some("ProjectsSelectionResult"),
    },
    MethodInfo {
        name: "projects.setSelection",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("ProjectsSetSelectionParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "projects.worktrees",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("ProjectsWorktreesParams"),
        result: Some("ProjectsWorktreesResult"),
    },
    MethodInfo {
        name: "providers.available",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("ProvidersAvailableParams"),
        result: Some("ProvidersAvailableResult"),
    },
    MethodInfo {
        name: "providers.call",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("ProvidersCallParams"),
        result: Some("Json"),
    },
    MethodInfo {
        name: "providers.extensions",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("ProvidersExtensionsParams"),
        result: Some("ProvidersExtensionsResult"),
    },
    MethodInfo {
        name: "secrets.delete",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("SecretsNameParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "secrets.get",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("SecretsNameParams"),
        result: Some("SecretsGetResult"),
    },
    MethodInfo {
        name: "secrets.set",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("SecretsSetParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "settings.changed",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: Some("SettingsChangedParams"),
        result: None,
    },
    MethodInfo {
        name: "settings.get",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("SettingsGetParams"),
        result: Some("SettingsGetResult"),
    },
    MethodInfo {
        name: "shutdown",
        kind: MethodKind::Request,
        direction: Direction::HostToSprout,
        params: None,
        result: Some("Null"),
    },
    MethodInfo {
        name: "sidecar.call",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("SidecarCallParams"),
        result: Some("Json"),
    },
    MethodInfo {
        name: "storage.cachePath",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: None,
        result: Some("StoragePathResult"),
    },
    MethodInfo {
        name: "storage.path",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: None,
        result: Some("StoragePathResult"),
    },
    MethodInfo {
        name: "storage.usage",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: None,
        result: Some("StorageUsageResult"),
    },
    MethodInfo {
        name: "streams.close",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("StreamsIdParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "streams.open",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("StreamsOpenParams"),
        result: Some("StreamsOpenResult"),
    },
    MethodInfo {
        name: "streams.read",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("StreamsReadParams"),
        result: Some("StreamsReadResult"),
    },
    MethodInfo {
        name: "streams.write",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("StreamsWriteParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "switchers.selected",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: Some("SwitchersSetCurrentParams"),
        result: None,
    },
    MethodInfo {
        name: "switchers.setCurrent",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("SwitchersSetCurrentParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "switchers.setItems",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("SwitchersSetItemsParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "terminal.close",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("TerminalIdParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "terminal.data",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: Some("TerminalDataParams"),
        result: None,
    },
    MethodInfo {
        name: "terminal.exit",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: Some("TerminalExitParams"),
        result: None,
    },
    MethodInfo {
        name: "terminal.open",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("TerminalOpenParams"),
        result: Some("TerminalOpenResult"),
    },
    MethodInfo {
        name: "terminal.resize",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("TerminalResizeParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "terminal.write",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("TerminalWriteParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "tools.ensure",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("ToolsEnsureParams"),
        result: Some("ToolsEnsureResult"),
    },
    MethodInfo {
        name: "ui.badge",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("UiBadgeParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "ui.confirm",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("UiConfirmParams"),
        result: Some("UiConfirmResult"),
    },
    MethodInfo {
        name: "ui.doubleShift",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: Some("UiDoubleShiftParams"),
        result: None,
    },
    MethodInfo {
        name: "ui.fullScreenChanged",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: Some("UiFullScreenChangedParams"),
        result: None,
    },
    MethodInfo {
        name: "ui.input",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("UiInputParams"),
        result: Some("UiInputResult"),
    },
    MethodInfo {
        name: "ui.notify",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("UiNotifyParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "ui.openWindow",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("UiOpenWindowParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "ui.progress",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("UiProgressParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "ui.quickPick",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("UiQuickPickParams"),
        result: Some("UiQuickPickResult"),
    },
    MethodInfo {
        name: "ui.resourceMenu",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("UiResourceMenuParams"),
        result: Some("UiResourceMenuResult"),
    },
    MethodInfo {
        name: "ui.setFullScreen",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("UiSetFullScreenParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "ui.setTabs",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("UiSetTabsParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "ui.statusItem",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("UiStatusItemParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "ui.tabActivated",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: Some("UiTabActivatedParams"),
        result: None,
    },
    MethodInfo {
        name: "ui.tabClosed",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: Some("UiTabClosedParams"),
        result: None,
    },
    MethodInfo {
        name: "ui.tabRequested",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: Some("UiTabRequestedParams"),
        result: None,
    },
    MethodInfo {
        name: "ui.windowClosed",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: Some("UiWindowClosedParams"),
        result: None,
    },
    MethodInfo {
        name: "ui.windowParams",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: Some("UiWindowParamsParams"),
        result: None,
    },
    MethodInfo {
        name: "workbench.current",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: None,
        result: Some("WorkbenchCurrentResult"),
    },
    MethodInfo {
        name: "workbench.layoutChanged",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: Some("WorkbenchLayoutChangedParams"),
        result: None,
    },
    MethodInfo {
        name: "workbench.setLayout",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("WorkbenchSetLayoutParams"),
        result: Some("Null"),
    },
    MethodInfo {
        name: "workbench.setSide",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: Some("WorkbenchSetSideParams"),
        result: Some("WorkbenchSetSideResult"),
    },
    MethodInfo {
        name: "workbench.side",
        kind: MethodKind::Request,
        direction: Direction::SproutToHost,
        params: None,
        result: Some("WorkbenchSideResult"),
    },
    MethodInfo {
        name: "workbench.sideChanged",
        kind: MethodKind::Notification,
        direction: Direction::HostToSprout,
        params: Some("WorkbenchSideChangedParams"),
        result: None,
    },
];
/// The host's own event topics and their payload types.
pub const TOPICS: &[TopicInfo] = &[
    TopicInfo {
        topic: "field.switched",
        payload: "EventsFieldPayload",
    },
    TopicInfo {
        topic: "fs.changed",
        payload: "EventsFsChangedPayload",
    },
    TopicInfo {
        topic: "fs.rescan",
        payload: "EventsFsRescanPayload",
    },
    TopicInfo {
        topic: "keymap.changed",
        payload: "EventsKeymapPayload",
    },
    TopicInfo {
        topic: "project.activated",
        payload: "Project",
    },
    TopicInfo {
        topic: "project.closed",
        payload: "Project",
    },
    TopicInfo {
        topic: "project.opened",
        payload: "Project",
    },
    TopicInfo {
        topic: "selection.changed",
        payload: "Selection",
    },
    TopicInfo {
        topic: "sidecar.restarted",
        payload: "EventsSidecarRestartedPayload",
    },
    TopicInfo {
        topic: "sprout.focused",
        payload: "EventsSproutPayload",
    },
    TopicInfo {
        topic: "sprout.hidden",
        payload: "EventsSproutPayload",
    },
    TopicInfo {
        topic: "theme.changed",
        payload: "EventsThemePayload",
    },
];
