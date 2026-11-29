    use super::*;

    #[test]
    fn config_defaults_to_all_off() {
        let cfg = PerceptionConfig::default();
        assert!(!cfg.enabled);
        assert!(!cfg.source_on(Source::Clipboard));
        assert!(!cfg.source_on(Source::ActiveApp));
        assert!(!cfg.source_on(Source::Downloads));
        assert!(!cfg.source_on(Source::WindowTitle));
        assert!(cfg.title_allowlist.is_empty());
        assert!(cfg.taught_nouns.is_empty());
    }

    #[test]
    fn source_needs_master_and_own_switch() {
        let mut cfg = PerceptionConfig::default();
        cfg.clipboard = true;
        assert!(!cfg.source_on(Source::Clipboard)); // master off
        cfg.enabled = true;
        assert!(cfg.source_on(Source::Clipboard));
        assert!(!cfg.source_on(Source::Downloads)); // own switch off
    }

    #[test]
    fn config_json_roundtrip_and_corrupt_fallback() {
        let dir = std::env::temp_dir().join("bonsai-perception-test");
        let path = dir.join("perception.json");
        let cfg = PerceptionConfig {
            enabled: true,
            clipboard: true,
            active_app: false,
            downloads: true,
            window_title: true,
            title_allowlist: vec!["Cursor".into()],
            taught_nouns: vec![TaughtNoun {
                needle: "bonsai".into(),
                label: "盆栽".into(),
            }],
        };
        save_config(&cfg, &path).unwrap();
        assert_eq!(load_config(&path), cfg);

        std::fs::write(&path, "{not json").unwrap();
        assert_eq!(load_config(&path), PerceptionConfig::default()); // fail safe off
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn old_config_without_screen_l2_fields_defaults() {
        let dir = std::env::temp_dir().join("bonsai-perception-legacy");
        let path = dir.join("perception.json");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            &path,
            r#"{"enabled":true,"clipboard":false,"active_app":true,"downloads":false}"#,
        )
        .unwrap();
        let cfg = load_config(&path);
        assert!(cfg.enabled && cfg.active_app);
        assert!(!cfg.window_title);
        assert!(cfg.title_allowlist.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn clipboard_is_flattened_and_capped() {
        assert_eq!(clip_clipboard("a\nb\tc", 100), "a b c");
        let long = "x".repeat(1500);
        let clipped = clip_clipboard(&long, MAX_CLIPBOARD_CHARS);
        assert_eq!(clipped.chars().count(), MAX_CLIPBOARD_CHARS + 1); // + ellipsis
        assert!(clipped.ends_with('…'));
    }

    #[test]
    fn fnv1a_is_stable_and_discriminating() {
        assert_eq!(fnv1a("hello"), fnv1a("hello"));
        assert_ne!(fnv1a("hello"), fnv1a("hellp"));
    }

    #[test]
    fn tick_dedups_clipboard_and_app_but_reports_new_downloads() {
        let mut cfg = PerceptionConfig {
            enabled: true,
            clipboard: true,
            active_app: true,
            downloads: true,
            ..Default::default()
        };
        let mut c = Collector::default();
        // First tick: one clipboard item, one app change. Downloads use the
        // real ~/Downloads listing (primed only in production spawn), which
        // in tests may add entries — asserted count-multiplicity, not names.
        let inputs = OsInputs {
            idle: Some(10.0),
            app: Some("Code".into()),
            clipboard: Some("hello".into()),
            ..Default::default()
        };
        let out = c.tick(&cfg, &inputs);
        assert_eq!(out[0].content, "clipboard: hello");
        assert_eq!(out[1].content, "app: Code");

        // Same content again → only possible new download files, never
        // duplicate clipboard/app events.
        let again = c.tick(&cfg, &inputs);
        assert!(again.iter().all(|s| s.source == Source::Downloads));

        // App switch → exactly one app event (plus no clipboard dup).
        let inputs = OsInputs {
            idle: Some(10.0),
            app: Some("Safari".into()),
            clipboard: Some("hello".into()),
            ..Default::default()
        };
        let out = c.tick(&cfg, &inputs);
        assert_eq!(
            out.iter().filter(|s| s.source != Source::Downloads).count(),
            1
        );
        assert!(out.iter().any(|s| s.content == "app: Safari"));

        // Master off → silent even with fresh content.
        cfg.enabled = false;
        let inputs = OsInputs {
            idle: Some(10.0),
            app: Some("Terminal".into()),
            clipboard: Some("fresh".into()),
            ..Default::default()
        };
        assert!(c.tick(&cfg, &inputs).is_empty());
    }

    #[test]
    fn window_title_only_for_allowlisted_apps() {
        let cfg = PerceptionConfig {
            enabled: true,
            active_app: true,
            window_title: true,
            title_allowlist: vec!["Cursor".into()],
            ..Default::default()
        };
        let mut c = Collector::default();
        // S2: Safari 不在名单 → 仅 app:，无 window:
        let out = c.tick(
            &cfg,
            &OsInputs {
                app: Some("Safari".into()),
                title: Some("Apple".into()),
                ..Default::default()
            },
        );
        assert!(out.iter().any(|s| s.content == "app: Safari"));
        assert!(!out.iter().any(|s| s.source == Source::WindowTitle));

        // S1: Cursor 在名单 → window:
        let out = c.tick(
            &cfg,
            &OsInputs {
                app: Some("Cursor".into()),
                title: Some("bonsai — perception.rs".into()),
                ..Default::default()
            },
        );
        assert!(out.iter().any(|s| s.content == "app: Cursor"));
        assert!(out.iter().any(|s| {
            s.content
                .starts_with("window: Cursor | bonsai — perception.rs")
        }));

        // 同标题再 tick → 不去重窗口以外的重复
        let again = c.tick(
            &cfg,
            &OsInputs {
                app: Some("Cursor".into()),
                title: Some("bonsai — perception.rs".into()),
                ..Default::default()
            },
        );
        assert!(!again.iter().any(|s| s.source == Source::WindowTitle));
    }

    #[test]
    fn taught_noun_replaces_raw_title() {
        let cfg = PerceptionConfig {
            enabled: true,
            window_title: true,
            title_allowlist: vec!["Cursor".into()],
            taught_nouns: vec![TaughtNoun {
                needle: "bonsai".into(),
                label: "盆栽".into(),
            }],
            ..Default::default()
        };
        let mut c = Collector::default();
        let out = c.tick(
            &cfg,
            &OsInputs {
                app: Some("Cursor".into()),
                title: Some("edit docs/zh/plan-screen-l2 · bonsai".into()),
                ..Default::default()
            },
        );
        assert!(out.iter().any(|s| s.content == "window: Cursor | 盆栽"));
    }

    #[test]
    fn window_title_off_never_emits_window_events() {
        let cfg = PerceptionConfig {
            enabled: true,
            active_app: true,
            window_title: false,
            title_allowlist: vec!["Cursor".into()],
            ..Default::default()
        };
        let mut c = Collector::default();
        let out = c.tick(
            &cfg,
            &OsInputs {
                app: Some("Cursor".into()),
                title: Some("secret".into()),
                ..Default::default()
            },
        );
        assert!(out.iter().any(|s| s.content == "app: Cursor"));
        assert!(!out.iter().any(|s| s.content.contains("window:")));
    }

    #[test]
    fn decision_input_maps_idle_and_value() {
        let mut s = LatestSignals::default();
        s.idle_secs = 2.0; // typing (input in the last 3s)
        let input = decision_input(&s, 0, false);
        assert!(input.is_typing);
        assert_eq!(input.idle_minutes, 0);
        assert!((input.value - 0.3).abs() < 1e-6);

        s.idle_secs = 400.0; // > 5 min idle
        let input = decision_input(&s, 5, false);
        assert!(!input.is_typing);
        assert_eq!(input.idle_minutes, 6);
        assert!((input.value - 0.8).abs() < 1e-6);
    }
