use crate::analyzer::PackageAnalyzer;
use crate::formatting::{bits_to_text, milliseconds_to_text, milliseconds_to_text_shorter};
use crate::models::ChannelData;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn write_line_split_dark(left: &str, right: &str) {
    println!("{}\x1b[90m   |   {}\x1b[0m", left, right);
}

fn write_line_red(text: &str) {
    println!("\x1b[31m{}\x1b[0m", text);
}

fn write_line_dark_gray(text: &str) {
    println!("\x1b[90m{}\x1b[0m", text);
}

pub fn display_channel_data(data: &ChannelData, identifier: &str) {
    let amount_of_vcs = data.VC_AmountOf;
    let amount_of_streams_watched = data.WatchingStream_AmountOf;
    let amount_of_streams_made = data.Streaming_AmountOf;
    let amount_of_messages = data.Messages_AmountOf;

    write_line_dark_gray("-=-=-=-=-=-=--=-=-=-=-=-=-=-=-=-=-=-=-=-=-=-=-");
    println!("{}\n", identifier);

    if amount_of_messages > 0 {
        let msgs_f = amount_of_messages as f64;
        println!("  [Messages]");
        println!("    Messages sent:        {}", amount_of_messages);
        write_line_split_dark(
            &format!("    Attachments sent:     {}", data.Messages_AttachmentsSent),
            &format!(
                "{:.3} average attachments per message",
                data.Messages_AttachmentsSent as f64 / msgs_f
            ),
        );
        write_line_split_dark(
            &format!("    Embeds sent:          {}", data.Messages_EmbedsSent),
            &format!(
                "{:.3} average embeds per message",
                data.Messages_EmbedsSent as f64 / msgs_f
            ),
        );
        write_line_split_dark(
            &format!("    Spoilers sent:        {}", data.Messages_SpoilersSent),
            &format!(
                "{:.3}% of all messages that are spoilered",
                (data.Messages_SpoilersSent as f64 / msgs_f) * 100.0
            ),
        );
        write_line_split_dark(
            &format!("    Words sent:           {}", data.Messages_WordsSent),
            &format!(
                "{:.3} average words per message",
                data.Messages_WordsSent as f64 / msgs_f
            ),
        );
        write_line_split_dark(
            &format!("    Characters sent:      {}", data.Messages_CharactersSent),
            &format!(
                "{:.3} average characters per message",
                data.Messages_CharactersSent as f64 / msgs_f
            ),
        );
        println!();
    } else {
        write_line_red("  [Messages] <-- NO DATA");
    }

    if amount_of_vcs > 0 {
        println!("  [Voice]");
        println!("    VCs joined:           {}", amount_of_vcs);
        write_line_split_dark(
            &format!(
                "    Time spent in VC:     {}",
                milliseconds_to_text(data.VC_TimeSpent)
            ),
            &format!(
                "{} average time in each vc session",
                milliseconds_to_text(data.VC_TimeSpent / amount_of_vcs)
            ),
        );
        write_line_split_dark(
            &format!(
                "    Time spent speaking:  {}",
                milliseconds_to_text(data.VC_TimeSpeaking)
            ),
            &format!(
                "{} average time spent speaking in each vc session",
                milliseconds_to_text(data.VC_TimeSpeaking / amount_of_vcs)
            ),
        );
        println!();
    } else {
        write_line_red("  [Voice] <-- NO DATA");
    }

    if amount_of_streams_made > 0 {
        let vcs_denom = amount_of_vcs.max(1);
        println!("  [Streaming]");
        println!("    Streams started:      {}", amount_of_streams_made);
        write_line_split_dark(
            &format!(
                "    Time spent streaming: {}",
                milliseconds_to_text(data.Streaming_TimeSpent)
            ),
            &format!(
                "{} average time spent streaming per vc",
                milliseconds_to_text(data.Streaming_TimeSpent / vcs_denom)
            ),
        );
        write_line_split_dark(
            &format!("    Data streamed:        {}", bits_to_text(data.Streaming_BitsSent)),
            &format!(
                "{} average data sent per stream",
                bits_to_text(data.Streaming_BitsSent / vcs_denom)
            ),
        );
        println!(
            "    Average fps:          {:.2}",
            data.Streaming_TotalAverageFPS as f64 / amount_of_streams_made as f64
        );
        println!();
    } else {
        write_line_red("  [Streaming] <-- NO DATA");
    }

    if amount_of_streams_watched > 0 {
        let vcs_denom = amount_of_vcs.max(1);
        println!("  [Watching streams]");
        println!("    Streams watched:      {}", amount_of_streams_watched);
        write_line_split_dark(
            &format!(
                "    Time spent watching:  {}",
                milliseconds_to_text(data.WatchingStream_TimeSpent)
            ),
            &format!(
                "{} average time spent watching streams each vc",
                milliseconds_to_text(data.WatchingStream_TimeSpent / vcs_denom)
            ),
        );
    } else {
        write_line_red("  [Watching streams] <-- NO DATA");
    }

    println!();
}

pub fn display_channel_data_short(data: &ChannelData) {
    if data.Messages_AmountOf > 0 {
        write_line_split_dark(
            &format!("            Messages sent:    {}", data.Messages_AmountOf),
            &format!(
                "Attachments: {} | Embeds: {}",
                data.Messages_AttachmentsSent, data.Messages_EmbedsSent
            ),
        );
    }
    if data.VC_AmountOf > 0 {
        write_line_split_dark(
            &format!("            VCs joined:       {}", data.VC_AmountOf),
            &format!(
                "Time spent in vcs: {}",
                milliseconds_to_text_shorter(data.VC_TimeSpent)
            ),
        );
    }
    if data.Streaming_AmountOf > 0 {
        write_line_split_dark(
            &format!("            Streams started:  {}", data.Streaming_AmountOf),
            &format!(
                "Time spent streaming: {} | Data sent: {}",
                milliseconds_to_text_shorter(data.Streaming_TimeSpent),
                bits_to_text(data.Streaming_BitsSent)
            ),
        );
    }
    println!();
}

pub fn display_best_channels(
    analyzer: &PackageAnalyzer,
    sorted: &[(i64, ChannelData)],
    amount_to_show: usize,
) {
    for (idx, (cid, data)) in sorted.iter().take(amount_to_show).enumerate() {
        println!(
            "          #{}: {}",
            idx + 1,
            analyzer.channel_id_to_name(*cid)
        );
        display_channel_data_short(data);
    }
}

pub fn print_console_report(analyzer: &PackageAnalyzer) {
    println!("\n\n\n\n");
    display_channel_data(&analyzer.global, "Lifetime data (Global)");
    display_channel_data(&analyzer.servers, "Lifetime data (Servers)");
    display_channel_data(&analyzer.groupchats, "Lifetime data (Groupchats)");
    display_channel_data(&analyzer.users, "Lifetime data (Dms)");
    display_channel_data(&analyzer.other, "Lifetime data (OTHER/UNKNOWN)");

    let mut by_messages: Vec<(i64, ChannelData)> = analyzer
        .per_channel
        .iter()
        .map(|(&k, v)| (k, v.clone()))
        .collect();
    by_messages.sort_by_key(|b| std::cmp::Reverse(b.1.Messages_AmountOf));

    write_line_dark_gray("____________________________________________________________");
    write_line_split_dark(
        "        [Top 10 lifetime channels]",
        "sorted by most messages",
    );
    display_best_channels(analyzer, &by_messages, 10);

    let mut by_vc: Vec<(i64, ChannelData)> = analyzer
        .per_channel
        .iter()
        .map(|(&k, v)| (k, v.clone()))
        .collect();
    by_vc.sort_by_key(|b| std::cmp::Reverse(b.1.VC_TimeSpent));

    write_line_dark_gray("____________________________________________________________");
    write_line_split_dark(
        "        [Top 10 lifetime channels]",
        "sorted by most voice chat time",
    );
    display_best_channels(analyzer, &by_vc, 10);

    println!("\n\n----------------------------------------------------------------------");
    println!("Yearly data");
    println!("----------------------------------------------------------------------\n");

    let mut years_desc: Vec<i64> = analyzer.per_year.keys().copied().collect();
    years_desc.sort_by(|a, b| b.cmp(a));

    for yr in years_desc {
        if let Some(yr_data) = analyzer.per_year.get(&yr) {
            println!("\n");
            display_channel_data(yr_data, &format!("Data for year {} (Global)", yr));

            if let Some(ch_map) = analyzer.per_channel_per_year.get(&yr) {
                let mut yr_by_msgs: Vec<(i64, ChannelData)> =
                    ch_map.iter().map(|(&k, v)| (k, v.clone())).collect();
                yr_by_msgs.sort_by_key(|b| std::cmp::Reverse(b.1.Messages_AmountOf));

                write_line_dark_gray("____________________________________________________________");
                write_line_split_dark(
                    &format!("        [Top 3 channels for year {}]", yr),
                    "sorted by most messages",
                );
                display_best_channels(analyzer, &yr_by_msgs, 3);

                let mut yr_by_vc: Vec<(i64, ChannelData)> =
                    ch_map.iter().map(|(&k, v)| (k, v.clone())).collect();
                yr_by_vc.sort_by_key(|b| std::cmp::Reverse(b.1.VC_TimeSpent));

                write_line_dark_gray("____________________________________________________________");
                write_line_split_dark(
                    &format!("       [Top 3 channels for year {}]", yr),
                    "sorted by most voice chat time",
                );
                display_best_channels(analyzer, &yr_by_vc, 3);
            }
        }
    }
}

pub fn export_wrapped_files(
    analyzer: &PackageAnalyzer,
    package_dir: &Path,
) -> Result<(PathBuf, Option<PathBuf>), String> {
    let payload = analyzer.to_export_payload();
    let json_pretty = serde_json::to_string_pretty(&payload)
        .map_err(|e| format!("Failed to serialize Wrapped JSON: {}", e))?;
    let json_compact = serde_json::to_string(&payload)
        .map_err(|e| format!("Failed to serialize compact Wrapped JSON: {}", e))?;

    let json_out_path = package_dir.join("discord_wrapped_data.json");
    fs::write(&json_out_path, &json_pretty)
        .map_err(|e| format!("Failed to write {}: {}", json_out_path.display(), e))?;
    println!(
        "\n[WRAPPED] Saved structured telemetry JSON to: {}",
        json_out_path.display()
    );

    let mut candidate_templates = vec![
        PathBuf::from("index.html"),
        PathBuf::from("discord_wrapped.html"),
        package_dir.join("index.html"),
        package_dir.join("discord_wrapped.html"),
    ];
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            candidate_templates.push(exe_dir.join("index.html"));
            candidate_templates.push(exe_dir.join("discord_wrapped.html"));
        }
    }

    let mut generated_html_path: Option<PathBuf> = None;
    for template in candidate_templates {
        if template.is_file() {
            if let Ok(raw_html) = fs::read_to_string(&template) {
                const MARKER: &str = "dataset: buildDemoDataset(),";
                if !raw_html.contains(MARKER) {
                    return Err(format!(
                        "Wrapped template {} is missing the expected marker `{}`; \
                         refusing to generate a report that would silently show \
                         demo data. Restore the marker in the template or update \
                         the exporter to match it.",
                        template.display(),
                        MARKER
                    ));
                }
                // Neutralize `<` so a channel/guild name containing "</script>"
                // cannot break out of the <script> block in the generated HTML.
                // `<` is valid in a JSON string and decodes back to `<`.
                let json_script_safe = json_compact.replace('<', "\\u003c");
                let injected = raw_html.replace(
                    MARKER,
                    &format!("dataset: {},", json_script_safe),
                );
                let out_html = package_dir.join("my_discord_wrapped.html");
                if fs::write(&out_html, injected).is_ok() {
                    println!(
                        "[WRAPPED] Generated standalone pre-loaded HTML report: {}",
                        out_html.display()
                    );
                    open_in_browser(&out_html);
                    generated_html_path = Some(out_html);
                }
            }
            break;
        }
    }

    Ok((json_out_path, generated_html_path))
}

fn open_in_browser(path: &Path) {
    // Detach stdio so a parent that captured our pipes (for example `cargo test`
    // via Command::output) is not kept alive by the browser process.
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("cmd")
            .args(["/C", "start", "", &path.to_string_lossy()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open")
            .arg(path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = Command::new("xdg-open")
            .arg(path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}
