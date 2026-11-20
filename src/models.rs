use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeMap;

/// Flexible deserializer that accepts either a JSON integer or a quoted string integer (Snowflake ID).
pub fn deserialize_opt_i64<'de, D>(deserializer: D) -> Result<Option<i64>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum IntOrStr {
        Int(i64),
        Str(String),
        Null,
    }

    match Option::<IntOrStr>::deserialize(deserializer)? {
        Some(IntOrStr::Int(v)) => Ok(Some(v)),
        Some(IntOrStr::Str(s)) => {
            let trimmed = s.trim().trim_matches('"');
            if trimmed.is_empty() || trimmed == "null" {
                Ok(None)
            } else {
                Ok(trimmed.parse::<i64>().ok())
            }
        }
        Some(IntOrStr::Null) | None => Ok(None),
    }
}

pub fn deserialize_i64_default<'de, D>(deserializer: D) -> Result<i64, D::Error>
where
    D: Deserializer<'de>,
{
    Ok(deserialize_opt_i64(deserializer)?.unwrap_or(0))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[allow(non_camel_case_types)]
pub enum ChannelType {
    GuildGeneric,
    Groupchat,
    UserDM,
    #[default]
    Other_Unhandled,
    Other_Unknown,
    Other_GuildUnknown,
}

impl ChannelType {
    pub fn as_str(&self) -> &'static str {
        match self {
            ChannelType::GuildGeneric => "GuildGeneric",
            ChannelType::Groupchat => "Groupchat",
            ChannelType::UserDM => "UserDM",
            ChannelType::Other_Unhandled => "Other_Unhandled",
            ChannelType::Other_Unknown => "Other_Unknown",
            ChannelType::Other_GuildUnknown => "Other_GuildUnknown",
        }
    }

    pub fn bucket_key(&self) -> &'static str {
        match self {
            ChannelType::GuildGeneric | ChannelType::Other_GuildUnknown => "Servers",
            ChannelType::Groupchat => "Groupchats",
            ChannelType::UserDM => "Users",
            ChannelType::Other_Unhandled | ChannelType::Other_Unknown => "Other",
        }
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct ChannelMetaData {
    #[serde(rename = "type", default = "default_unknown_str")]
    pub channel_type: String,
}

fn default_unknown_str() -> String {
    "unknown".to_string()
}

#[derive(Debug, Clone, Deserialize)]
pub struct EventClassification {
    #[serde(default = "default_unknown_str")]
    pub event_type: String,
    #[serde(default, deserialize_with = "deserialize_opt_i64")]
    pub channel_id: Option<i64>,
    #[serde(default, deserialize_with = "deserialize_opt_i64")]
    pub guild_id: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VideoStreamEndedEvent {
    #[serde(default, deserialize_with = "deserialize_i64_default")]
    pub duration: i64,
    #[serde(default, deserialize_with = "deserialize_i64_default")]
    pub avg_bitrate: i64,
    #[serde(default, deserialize_with = "deserialize_i64_default")]
    pub avg_fps: i64,
    #[serde(default = "default_unknown_str")]
    pub participant_type: String,
    #[serde(default, deserialize_with = "deserialize_i64_default")]
    pub max_viewers: i64,
    #[serde(default)]
    pub share_application_name: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_i64")]
    pub guild_id: Option<i64>,
    #[serde(default, deserialize_with = "deserialize_i64_default")]
    pub channel_id: i64,
    #[serde(default)]
    pub timestamp: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VoiceDisconnectEvent {
    #[serde(default, deserialize_with = "deserialize_i64_default")]
    pub duration: i64,
    #[serde(default, deserialize_with = "deserialize_i64_default")]
    pub duration_listening: i64,
    #[serde(default, deserialize_with = "deserialize_i64_default")]
    pub duration_participation: i64,
    #[serde(default, deserialize_with = "deserialize_i64_default")]
    pub duration_speaking: i64,
    #[serde(default, deserialize_with = "deserialize_i64_default")]
    pub duration_connected: i64,
    #[serde(default, deserialize_with = "deserialize_opt_i64")]
    pub guild_id: Option<i64>,
    #[serde(default, deserialize_with = "deserialize_i64_default")]
    pub channel_id: i64,
    #[serde(default, deserialize_with = "deserialize_i64_default")]
    pub channel_type: i64,
    #[serde(default)]
    pub timestamp: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SendMessageEvent {
    #[serde(default, deserialize_with = "deserialize_i64_default")]
    pub num_attachments: i64,
    #[serde(default, deserialize_with = "deserialize_i64_default")]
    pub num_embeds: i64,
    #[serde(default)]
    pub emoji_only: bool,
    #[serde(default)]
    pub has_spoiler: bool,
    #[serde(default)]
    pub is_friend: bool,
    #[serde(default, deserialize_with = "deserialize_i64_default")]
    pub word_count: i64,
    #[serde(default, deserialize_with = "deserialize_i64_default")]
    pub length: i64,
    #[serde(default, deserialize_with = "deserialize_i64_default")]
    pub message_type: i64,
    #[serde(default, deserialize_with = "deserialize_opt_i64")]
    pub server: Option<i64>,
    #[serde(default, deserialize_with = "deserialize_i64_default")]
    pub channel: i64,
    #[serde(default, deserialize_with = "deserialize_i64_default")]
    pub channel_type: i64,
    #[serde(default)]
    pub timestamp: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct ChannelData {
    // Voice Chat
    pub VC_AmountOf: i64,
    pub VC_TimeSpent: i64,
    pub VC_TimeDeafened: i64,
    pub VC_TimeMuted: i64,
    pub VC_TimeSpeaking: i64,

    // Streaming
    pub Streaming_AmountOf: i64,
    pub Streaming_TimeSpent: i64,
    pub Streaming_BitsSent: i64,
    pub Streaming_TotalAverageFPS: i64,

    // Watching streams
    pub WatchingStream_AmountOf: i64,
    pub WatchingStream_TimeSpent: i64,

    // Messages
    pub Messages_AmountOf: i64,
    pub Messages_AttachmentsSent: i64,
    pub Messages_EmbedsSent: i64,
    pub Messages_SpoilersSent: i64,
    pub Messages_WordsSent: i64,
    pub Messages_CharactersSent: i64,
}

impl ChannelData {
    pub fn increment_voice_disconnect(&mut self, voice_data: &VoiceDisconnectEvent) {
        let duration_ms = voice_data.duration.max(0);
        self.VC_AmountOf += 1;
        self.VC_TimeSpent += duration_ms;
        self.VC_TimeDeafened +=
            (voice_data.duration_connected - voice_data.duration_listening).max(0) * 1000;
        self.VC_TimeMuted +=
            (voice_data.duration_connected - voice_data.duration_participation).max(0) * 1000;
        self.VC_TimeSpeaking += voice_data.duration_speaking.max(0) * 1000;
    }

    pub fn increment_video_stream_ended(&mut self, stream_data: &VideoStreamEndedEvent) {
        match stream_data.participant_type.as_str() {
            "streamer" | "sender" => {
                let duration_ms = stream_data.duration.max(0) * 1000;
                self.Streaming_AmountOf += 1;
                self.Streaming_TimeSpent += duration_ms;
                self.Streaming_BitsSent +=
                    stream_data.avg_bitrate.max(0) * (duration_ms / 1000);
                self.Streaming_TotalAverageFPS += stream_data.avg_fps.max(0);
            }
            "receiver" => {
                let duration_ms = stream_data.duration.max(0) * 1000;
                self.WatchingStream_AmountOf += 1;
                self.WatchingStream_TimeSpent += duration_ms;
            }
            _ => {}
        }
    }

    pub fn increment_send_message(&mut self, message_data: &SendMessageEvent) {
        self.Messages_AmountOf += 1;
        self.Messages_AttachmentsSent += message_data.num_attachments.max(0);
        self.Messages_EmbedsSent += message_data.num_embeds.max(0);
        if message_data.has_spoiler {
            self.Messages_SpoilersSent += 1;
        }
        self.Messages_WordsSent += message_data.word_count.max(0);
        self.Messages_CharactersSent += message_data.length.max(0);
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub struct YearlyCategoryBuckets {
    pub Servers: ChannelData,
    pub Groupchats: ChannelData,
    pub Users: ChannelData,
    pub Other: ChannelData,
}

impl YearlyCategoryBuckets {
    pub fn get_mut(&mut self, channel_type: ChannelType) -> &mut ChannelData {
        match channel_type.bucket_key() {
            "Servers" => &mut self.Servers,
            "Groupchats" => &mut self.Groupchats,
            "Users" => &mut self.Users,
            _ => &mut self.Other,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub struct ExportedChannelMeta {
    pub id: String,
    pub name: String,
    pub anonName: String,
    #[serde(rename = "type")]
    pub channel_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub struct WrappedExportPayload {
    pub sourceLabel: String,
    pub packetName: String,
    pub Global: ChannelData,
    pub Servers: ChannelData,
    pub Groupchats: ChannelData,
    pub Users: ChannelData,
    pub Other: ChannelData,
    pub PerChannel: BTreeMap<String, ChannelData>,
    pub PerYear: BTreeMap<String, ChannelData>,
    pub PerYearCategories: BTreeMap<String, YearlyCategoryBuckets>,
    pub PerChannelPerYear: BTreeMap<String, BTreeMap<String, ChannelData>>,
    pub ChannelMeta: BTreeMap<String, ExportedChannelMeta>,
}
