use crate::formatting::{anonymize_guild_or_channel_id, extract_year_from_timestamp};
use crate::models::{
    ChannelData, ChannelMetaData, ChannelType, EventClassification, ExportedChannelMeta,
    SendMessageEvent, VideoStreamEndedEvent, VoiceDisconnectEvent, WrappedExportPayload,
    YearlyCategoryBuckets,
};
use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

pub struct AnalyzerConfig {
    pub do_anonymize_guids: bool,
    pub cutoff_year: i64,
    pub cutoff_file_line: u64,
}

impl Default for AnalyzerConfig {
    fn default() -> Self {
        Self {
            do_anonymize_guids: false,
            cutoff_year: 123,
            cutoff_file_line: 800_000_000,
        }
    }
}

pub struct PackageAnalyzer {
    pub config: AnalyzerConfig,
    pub packet_file_name: String,
    pub global: ChannelData,
    pub servers: ChannelData,
    pub groupchats: ChannelData,
    pub users: ChannelData,
    pub other: ChannelData,
    pub per_channel: BTreeMap<i64, ChannelData>,
    pub per_year: BTreeMap<i64, ChannelData>,
    pub per_year_categories: BTreeMap<i64, YearlyCategoryBuckets>,
    pub per_channel_per_year: BTreeMap<i64, BTreeMap<i64, ChannelData>>,
    pub channel_type_cache: HashMap<i64, ChannelType>,
    pub channel_id_to_guild_id: BTreeMap<i64, i64>,
    pub channel_name_index: BTreeMap<i64, String>,
    pub guild_name_index: BTreeMap<i64, String>,
    pub classification_map: BTreeMap<String, i64>,
}

impl PackageAnalyzer {
    pub fn new(config: AnalyzerConfig) -> Self {
        Self {
            config,
            packet_file_name: String::new(),
            global: ChannelData::default(),
            servers: ChannelData::default(),
            groupchats: ChannelData::default(),
            users: ChannelData::default(),
            other: ChannelData::default(),
            per_channel: BTreeMap::new(),
            per_year: BTreeMap::new(),
            per_year_categories: BTreeMap::new(),
            per_channel_per_year: BTreeMap::new(),
            channel_type_cache: HashMap::new(),
            channel_id_to_guild_id: BTreeMap::new(),
            channel_name_index: BTreeMap::new(),
            guild_name_index: BTreeMap::new(),
            classification_map: BTreeMap::new(),
        }
    }

    pub fn load_indices(&mut self, package_dir: &Path) -> Result<(), String> {
        let messages_index_path = package_dir.join("messages").join("index.json");
        if !messages_index_path.is_file() {
            return Err(format!(
                "Path does not contain 'messages/index.json': {}",
                messages_index_path.display()
            ));
        }

        let raw_messages_idx = fs::read_to_string(&messages_index_path)
            .map_err(|e| format!("Failed to read messages/index.json: {}", e))?;
        let parsed_messages: BTreeMap<String, Option<String>> =
            serde_json::from_str(&raw_messages_idx)
                .map_err(|e| format!("Invalid JSON in messages/index.json: {}", e))?;

        for (k, v) in parsed_messages {
            if let Ok(cid) = k.parse::<i64>() {
                self.channel_name_index
                    .insert(cid, v.unwrap_or_else(|| format!("Channel #{}", cid)));
            }
        }

        // Check both `Servers/index.json` and lowercase `servers/index.json`
        let servers_candidates = [
            package_dir.join("Servers").join("index.json"),
            package_dir.join("servers").join("index.json"),
        ];
        for candidate in &servers_candidates {
            if candidate.is_file() {
                if let Ok(raw_servers_idx) = fs::read_to_string(candidate) {
                    if let Ok(parsed_servers) =
                        serde_json::from_str::<BTreeMap<String, Option<String>>>(&raw_servers_idx)
                    {
                        for (k, v) in parsed_servers {
                            if let Ok(gid) = k.parse::<i64>() {
                                self.guild_name_index
                                    .insert(gid, v.unwrap_or_else(|| format!("Server #{}", gid)));
                            }
                        }
                    }
                }
                break;
            }
        }

        Ok(())
    }

    pub fn locate_events_file(package_dir: &Path) -> Result<PathBuf, String> {
        let analytics_dirs = [
            package_dir.join("Activity").join("analytics"),
            package_dir.join("activity").join("analytics"),
        ];

        let mut latest_found: Option<PathBuf> = None;
        for dir in &analytics_dirs {
            if !dir.is_dir() {
                continue;
            }
            for year in 2016..=2040 {
                let candidate = dir.join(format!("events-{}-00000-of-00001.json", year));
                if candidate.is_file() {
                    latest_found = Some(candidate);
                }
            }
            if latest_found.is_none() {
                if let Ok(entries) = fs::read_dir(dir) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                            if name.starts_with("events-") && name.ends_with(".json") && path.is_file()
                            {
                                latest_found = Some(path);
                            }
                        }
                    }
                }
            }
        }

        latest_found.ok_or_else(|| {
            "Could not find Activity/analytics/events-YYYY-00000-of-00001.json in the data package."
                .to_string()
        })
    }

    fn resolve_stream_channel_type(
        &mut self,
        ev: &VideoStreamEndedEvent,
        package_dir: &Path,
    ) -> ChannelType {
        if let Some(&cached) = self.channel_type_cache.get(&ev.channel_id) {
            return cached;
        }

        if ev.guild_id.is_some() {
            self.channel_type_cache
                .insert(ev.channel_id, ChannelType::GuildGeneric);
            return ChannelType::GuildGeneric;
        } else if ev.max_viewers >= 2 {
            self.channel_type_cache
                .insert(ev.channel_id, ChannelType::Groupchat);
            return ChannelType::Groupchat;
        }

        let channel_json_path = package_dir
            .join("messages")
            .join(format!("c{}", ev.channel_id))
            .join("channel.json");

        if !channel_json_path.is_file() {
            println!(
                "Channel has no message data, cannot determine type for #{}",
                anonymize_guild_or_channel_id(Some(ev.channel_id), self.config.do_anonymize_guids)
            );
            return ChannelType::Other_Unhandled;
        }

        let meta = fs::read_to_string(&channel_json_path)
            .ok()
            .and_then(|s| serde_json::from_str::<ChannelMetaData>(&s).ok())
            .unwrap_or_default();

        match meta.channel_type.as_str() {
            "GROUP_DM" => {
                self.channel_type_cache
                    .insert(ev.channel_id, ChannelType::Groupchat);
                ChannelType::Groupchat
            }
            "DM" => {
                self.channel_type_cache
                    .insert(ev.channel_id, ChannelType::UserDM);
                ChannelType::UserDM
            }
            "GUILD_TEXT" => {
                self.channel_type_cache
                    .insert(ev.channel_id, ChannelType::GuildGeneric);
                ChannelType::GuildGeneric
            }
            other_type => {
                if other_type.contains("GUILD") {
                    ChannelType::Other_GuildUnknown
                } else {
                    ChannelType::Other_Unhandled
                }
            }
        }
    }

    fn resolve_voice_channel_type(&mut self, ev: &VoiceDisconnectEvent) -> ChannelType {
        let resolved = match ev.channel_type {
            0 => ChannelType::Other_GuildUnknown,
            1 => ChannelType::UserDM,
            2 => ChannelType::GuildGeneric,
            3 => ChannelType::Groupchat,
            _ => {
                if ev.guild_id.is_some() {
                    ChannelType::Other_GuildUnknown
                } else {
                    ChannelType::Other_Unhandled
                }
            }
        };
        self.channel_type_cache.insert(ev.channel_id, resolved);
        resolved
    }

    fn resolve_message_channel_type(&mut self, ev: &SendMessageEvent) -> ChannelType {
        let resolved = match ev.channel_type {
            0 => ChannelType::GuildGeneric,
            1 => ChannelType::UserDM,
            3 => ChannelType::Groupchat,
            2 | 5 | 10 | 11 | 12 | 13 | 15 => ChannelType::Other_GuildUnknown,
            _ => {
                if ev.server.is_some() {
                    ChannelType::Other_GuildUnknown
                } else {
                    ChannelType::Other_Unhandled
                }
            }
        };
        self.channel_type_cache.insert(ev.channel, resolved);
        resolved
    }

    fn category_bucket_mut(&mut self, channel_type: ChannelType) -> &mut ChannelData {
        match channel_type {
            ChannelType::GuildGeneric | ChannelType::Other_GuildUnknown => &mut self.servers,
            ChannelType::Groupchat => &mut self.groupchats,
            ChannelType::UserDM => &mut self.users,
            ChannelType::Other_Unhandled | ChannelType::Other_Unknown => &mut self.other,
        }
    }

    pub fn process_package(&mut self, package_dir: &Path) -> Result<(), String> {
        self.load_indices(package_dir)?;
        let events_path = Self::locate_events_file(package_dir)?;
        self.packet_file_name = events_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("events.json")
            .to_string();

        // Count lines for progress reporting
        let mut total_lines: u64 = 0;
        {
            let file = File::open(&events_path)
                .map_err(|e| format!("Failed to open {}: {}", events_path.display(), e))?;
            let mut reader = BufReader::with_capacity(128 * 1024, file);
            let mut buf = String::new();
            while reader
                .read_line(&mut buf)
                .map_err(|e| format!("Read error: {}", e))?
                > 0
            {
                total_lines += 1;
                if total_lines.is_multiple_of(150_000) {
                    println!(
                        "Calculating file size {}: {} lines",
                        events_path.display(),
                        total_lines
                    );
                }
                buf.clear();
            }
        }

        println!("Processing telemetry events ({} total lines)...", total_lines);

        let file = File::open(&events_path)
            .map_err(|e| format!("Failed to reopen {}: {}", events_path.display(), e))?;
        let mut reader = BufReader::with_capacity(128 * 1024, file);
        let mut line = String::new();
        let mut current_line: u64 = 0;

        while reader
            .read_line(&mut line)
            .map_err(|e| format!("Read error: {}", e))?
            > 0
        {
            current_line += 1;
            if current_line > self.config.cutoff_file_line {
                break;
            }
            if current_line.is_multiple_of(200_000) && total_lines > 0 {
                let pct = (current_line as f64 / total_lines as f64) * 100.0;
                println!(
                    "Progress: {:.1}% ({}/{} lines parsed)",
                    pct, current_line, total_lines
                );
            }

            self.process_event_line(line.trim(), package_dir);
            line.clear();
        }

        Ok(())
    }

    pub fn process_event_line(&mut self, line_data: &str, package_dir: &Path) {
        if line_data.is_empty() {
            return;
        }

        let classification: EventClassification = match serde_json::from_str(line_data) {
            Ok(c) => c,
            Err(_) => return,
        };

        if let (Some(gid), Some(cid)) = (classification.guild_id, classification.channel_id) {
            let entry = self.channel_id_to_guild_id.entry(cid).or_insert(gid);
            if gid > *entry {
                *entry = gid;
            }
        }

        match classification.event_type.as_str() {
            "voice_disconnect" => {
                if let Ok(ev) = serde_json::from_str::<VoiceDisconnectEvent>(line_data) {
                    let year = match extract_year_from_timestamp(&ev.timestamp) {
                        Some(y) if y >= self.config.cutoff_year => y,
                        _ => return,
                    };
                    let ctype = self.resolve_voice_channel_type(&ev);
                    self.global.increment_voice_disconnect(&ev);
                    self.category_bucket_mut(ctype)
                        .increment_voice_disconnect(&ev);
                    self.per_channel
                        .entry(ev.channel_id)
                        .or_default()
                        .increment_voice_disconnect(&ev);
                    self.per_year
                        .entry(year)
                        .or_default()
                        .increment_voice_disconnect(&ev);
                    self.per_year_categories
                        .entry(year)
                        .or_default()
                        .get_mut(ctype)
                        .increment_voice_disconnect(&ev);
                    self.per_channel_per_year
                        .entry(year)
                        .or_default()
                        .entry(ev.channel_id)
                        .or_default()
                        .increment_voice_disconnect(&ev);
                }
            }
            "video_stream_ended" => {
                if let Ok(ev) = serde_json::from_str::<VideoStreamEndedEvent>(line_data) {
                    let year = match extract_year_from_timestamp(&ev.timestamp) {
                        Some(y) if y >= self.config.cutoff_year => y,
                        _ => return,
                    };
                    let ctype = self.resolve_stream_channel_type(&ev, package_dir);
                    self.global.increment_video_stream_ended(&ev);
                    self.category_bucket_mut(ctype)
                        .increment_video_stream_ended(&ev);
                    self.per_channel
                        .entry(ev.channel_id)
                        .or_default()
                        .increment_video_stream_ended(&ev);
                    self.per_year
                        .entry(year)
                        .or_default()
                        .increment_video_stream_ended(&ev);
                    self.per_year_categories
                        .entry(year)
                        .or_default()
                        .get_mut(ctype)
                        .increment_video_stream_ended(&ev);
                    self.per_channel_per_year
                        .entry(year)
                        .or_default()
                        .entry(ev.channel_id)
                        .or_default()
                        .increment_video_stream_ended(&ev);
                }
            }
            "send_message" => {
                if let Ok(ev) = serde_json::from_str::<SendMessageEvent>(line_data) {
                    let year = match extract_year_from_timestamp(&ev.timestamp) {
                        Some(y) if y >= self.config.cutoff_year => y,
                        _ => return,
                    };
                    if let Some(gid) = ev.server {
                        let entry = self.channel_id_to_guild_id.entry(ev.channel).or_insert(gid);
                        if gid > *entry {
                            *entry = gid;
                        }
                    }
                    let ctype = self.resolve_message_channel_type(&ev);
                    self.global.increment_send_message(&ev);
                    self.category_bucket_mut(ctype).increment_send_message(&ev);
                    self.per_channel
                        .entry(ev.channel)
                        .or_default()
                        .increment_send_message(&ev);
                    self.per_year
                        .entry(year)
                        .or_default()
                        .increment_send_message(&ev);
                    self.per_year_categories
                        .entry(year)
                        .or_default()
                        .get_mut(ctype)
                        .increment_send_message(&ev);
                    self.per_channel_per_year
                        .entry(year)
                        .or_default()
                        .entry(ev.channel)
                        .or_default()
                        .increment_send_message(&ev);
                }
            }
            _ => {}
        }
    }

    pub fn channel_id_to_name(&self, channel_id: i64) -> String {
        if self.config.do_anonymize_guids {
            return "[Name hidden]".to_string();
        }
        if let Some(name) = self.channel_name_index.get(&channel_id) {
            return name.clone();
        }
        if let Some(&guild_id) = self.channel_id_to_guild_id.get(&channel_id) {
            if let Some(guild_name) = self.guild_name_index.get(&guild_id) {
                return format!(
                    "[!] <UNKNOWN CHANNEL [{}]> in {}",
                    channel_id, guild_name
                );
            } else {
                return format!(
                    "[!!] <UNKNOWN CHANNEL[{}]> in <UNKNOWN GUILD [{}]>",
                    channel_id, guild_id
                );
            }
        }
        format!("[!!!] <UNKNOWN CHANNEL [{}]>", channel_id)
    }

    pub fn to_export_payload(&self) -> WrappedExportPayload {
        let per_channel_str: BTreeMap<String, ChannelData> = self
            .per_channel
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect();

        let per_year_str: BTreeMap<String, ChannelData> = self
            .per_year
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect();

        let per_year_cats_str: BTreeMap<String, YearlyCategoryBuckets> = self
            .per_year_categories
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect();

        let per_channel_per_year_str: BTreeMap<String, BTreeMap<String, ChannelData>> = self
            .per_channel_per_year
            .iter()
            .map(|(yr, map)| {
                let inner = map
                    .iter()
                    .map(|(cid, cd)| (cid.to_string(), cd.clone()))
                    .collect();
                (yr.to_string(), inner)
            })
            .collect();

        let mut channel_meta = BTreeMap::new();
        for &cid in self.per_channel.keys() {
            let cid_str = cid.to_string();
            let suffix = if cid_str.len() > 4 {
                &cid_str[cid_str.len() - 4..]
            } else {
                &cid_str[..]
            };
            let ctype = self
                .channel_type_cache
                .get(&cid)
                .copied()
                .unwrap_or(ChannelType::GuildGeneric);
            let anon_name = format!("Channel #{}", suffix);
            channel_meta.insert(
                cid_str.clone(),
                ExportedChannelMeta {
                    id: cid_str,
                    name: self.channel_id_to_name(cid),
                    anonName: anon_name,
                    channel_type: ctype.as_str().to_string(),
                },
            );
        }

        WrappedExportPayload {
            sourceLabel: "RUST VCV2 ENGINE".to_string(),
            packetName: self.packet_file_name.clone(),
            Global: self.global.clone(),
            Servers: self.servers.clone(),
            Groupchats: self.groupchats.clone(),
            Users: self.users.clone(),
            Other: self.other.clone(),
            PerChannel: per_channel_str,
            PerYear: per_year_str,
            PerYearCategories: per_year_cats_str,
            PerChannelPerYear: per_channel_per_year_str,
            ChannelMeta: channel_meta,
        }
    }
}
