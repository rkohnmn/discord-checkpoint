use std::fs;
use std::path::PathBuf;

#[test]
fn test_formatting_and_ndjson_pipeline() {
    let tmp_dir = std::env::temp_dir().join("discord_wrapped_rust_test_pkg");
    let _ = fs::remove_dir_all(&tmp_dir);
    fs::create_dir_all(tmp_dir.join("messages")).unwrap();
    fs::create_dir_all(tmp_dir.join("Servers")).unwrap();
    fs::create_dir_all(tmp_dir.join("Activity").join("analytics")).unwrap();

    fs::write(
        tmp_dir.join("messages").join("index.json"),
        r##"{"101": "Direct Message with @kieran", "202": "#general"}"##,
    )
    .unwrap();
    fs::write(
        tmp_dir.join("Servers").join("index.json"),
        r#"{"999": "Raid HQ"}"#,
    )
    .unwrap();

    let events_ndjson = [
        r#"{"event_type":"send_message","channel":"101","channel_type":1,"word_count":12,"length":64,"num_attachments":1,"num_embeds":0,"has_spoiler":false,"timestamp":"2025-04-10T12:00:00Z"}"#,
        r#"{"event_type":"voice_disconnect","channel_id":202,"guild_id":999,"channel_type":2,"duration":3600000,"duration_connected":3600,"duration_speaking":1800,"duration_listening":3500,"duration_participation":3400,"timestamp":"2025-04-10T13:00:00Z"}"#,
        r#"{"event_type":"video_stream_ended","channel_id":202,"guild_id":999,"participant_type":"streamer","duration":1800,"avg_bitrate":4000000,"avg_fps":60,"max_viewers":4,"timestamp":"2025-04-10T13:30:00Z"}"#,
    ]
    .join("\n");

    fs::write(
        tmp_dir
            .join("Activity")
            .join("analytics")
            .join("events-2025-00000-of-00001.json"),
        events_ndjson,
    )
    .unwrap();

    let output = std::process::Command::new(env!("CARGO_BIN_EXE_discord_data_summarizer_vc2"))
        .arg(&tmp_dir)
        .output()
        .expect("Failed to execute binary");

    assert!(output.status.success());
    let json_file: PathBuf = tmp_dir.join("discord_wrapped_data.json");
    assert!(json_file.is_file());

    let raw_json = fs::read_to_string(&json_file).unwrap();
    assert!(raw_json.contains("\"Messages_AmountOf\": 1"));
    assert!(raw_json.contains("\"VC_TimeSpent\": 3600000"));
    assert!(raw_json.contains("\"Streaming_AmountOf\": 1"));

    let html_file = tmp_dir.join("my_discord_wrapped.html");
    assert!(
        html_file.is_file(),
        "CLI should emit a pre-loaded Wrapped HTML report"
    );
    let html = fs::read_to_string(&html_file).unwrap();
    assert!(
        !html.contains("dataset: buildDemoDataset(),"),
        "exported HTML must replace the demo dataset marker"
    );
    assert!(html.contains("\"Messages_AmountOf\":1") || html.contains("\"Messages_AmountOf\": 1"));

    let _ = fs::remove_dir_all(&tmp_dir);
}

#[test]
fn test_wrapped_html_escapes_script_breakout_in_channel_names() {
    let tmp_dir = std::env::temp_dir().join("discord_wrapped_rust_test_xss_pkg");
    let _ = fs::remove_dir_all(&tmp_dir);
    fs::create_dir_all(tmp_dir.join("messages")).unwrap();
    fs::create_dir_all(tmp_dir.join("Servers")).unwrap();
    fs::create_dir_all(tmp_dir.join("Activity").join("analytics")).unwrap();

    fs::write(
        tmp_dir.join("messages").join("index.json"),
        r##"{"101": "Direct Message with @kieran", "202": "#general </script><script>alert(1)</script>"}"##,
    )
    .unwrap();
    fs::write(
        tmp_dir.join("Servers").join("index.json"),
        r#"{"999": "Raid HQ"}"#,
    )
    .unwrap();

    let events_ndjson = r#"{"event_type":"voice_disconnect","channel_id":202,"guild_id":999,"channel_type":2,"duration":3600000,"duration_connected":3600,"duration_speaking":1800,"duration_listening":3500,"duration_participation":3400,"timestamp":"2025-04-10T13:00:00Z"}"#;

    fs::write(
        tmp_dir
            .join("Activity")
            .join("analytics")
            .join("events-2025-00000-of-00001.json"),
        events_ndjson,
    )
    .unwrap();

    let output = std::process::Command::new(env!("CARGO_BIN_EXE_discord_data_summarizer_vc2"))
        .arg(&tmp_dir)
        .output()
        .expect("Failed to execute binary");

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let html = fs::read_to_string(tmp_dir.join("my_discord_wrapped.html")).unwrap();
    assert!(
        html.contains("\\u003c/script>"),
        "channel names containing '<' must be escaped before HTML injection"
    );
    assert!(
        !html.contains("#general </script><script>alert(1)</script>"),
        "raw script-breakout channel name must not appear in the generated HTML"
    );

    let _ = fs::remove_dir_all(&tmp_dir);
}
