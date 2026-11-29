    use super::*;

    fn temp_base(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "bonsai-faceskins-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// 最小可读 PNG 头（仅 IHDR 有意义，供 magic + 尺寸校验）。
    fn png_bytes_sized(w: u32, h: u32) -> Vec<u8> {
        let mut v = vec![0x89u8, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        v.extend_from_slice(&13u32.to_be_bytes()); // IHDR length
        v.extend_from_slice(b"IHDR");
        v.extend_from_slice(&w.to_be_bytes());
        v.extend_from_slice(&h.to_be_bytes());
        v.extend_from_slice(&[8, 2, 0, 0, 0]); // bit depth / color / filter / interlace
        v.extend_from_slice(&[0, 0, 0, 0]); // fake CRC
        v
    }

    fn png_bytes() -> Vec<u8> {
        png_bytes_sized(512, 512)
    }

    #[test]
    fn skin_id_whitelist() {
        assert!(validate_skin_id("c-k3f9q2ab").is_ok());
        for bad in [
            "",
            "c-K3F9Q2AB",  // 大写
            "c-k3f9q2a",   // 8 位不够
            "c-k3f9q2abc", // 超长
            "x-k3f9q2ab",  // 前缀
            "c-k3f9_q2a",  // 非法字符
            "../evil0000",
            "c-../../..",
        ] {
            assert!(validate_skin_id(bad).is_err(), "id: {bad}");
        }
    }

    #[test]
    fn resolve_rejects_unknown_and_outside() {
        let base = temp_base("resolve");
        assert!(resolve_skin_dir(&base, "c-aaaaaaaa").is_err());
        // 合法形状但目录不存在 → unknown
        fs::create_dir_all(skins_dir(&base)).unwrap();
        assert!(resolve_skin_dir(&base, "c-aaaaaaaa").is_err());
    }

    #[test]
    fn create_and_list_roundtrip() {
        let base = temp_base("roundtrip");
        let m = create_inner(&base, "  我的猫  ").unwrap();
        assert_eq!(m.name, "我的猫");
        assert!(validate_skin_id(&m.id).is_ok());
        assert!(m.slots.is_empty());

        std::thread::sleep(std::time::Duration::from_millis(2));
        let m2 = create_inner(&base, "第二套").unwrap();
        let all = list_inner(&base).unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].id, m.id); // created_at 升序
        assert_eq!(all[1].id, m2.id);

        // 名称校验
        assert!(create_inner(&base, "").is_err());
        assert!(create_inner(&base, "  ").is_err());
        assert!(create_inner(&base, &"长".repeat(21)).is_err());
        // 上限
        for i in 0..8 {
            create_inner(&base, &format!("皮肤{i}")).unwrap();
        }
        assert!(create_inner(&base, "第十套").is_err());
    }

    #[test]
    fn detect_image_kind_by_magic_not_extension() {
        assert_eq!(detect_image_kind(&png_bytes()), Some("png"));
        let mut jpg = vec![0xFF, 0xD8, 0xFF, 0xE0];
        jpg.extend(std::iter::repeat(0u8).take(32));
        assert_eq!(detect_image_kind(&jpg), Some("jpg"));
        let mut webp = b"RIFFxxxxWEBPVP8 ".to_vec();
        webp.extend(std::iter::repeat(0u8).take(16));
        assert_eq!(detect_image_kind(&webp), Some("webp"));
        // 假 PNG（扩展名改的 JPEG/文本）→ 拒绝
        assert_eq!(detect_image_kind(b"GIF89a......"), None);
        assert_eq!(detect_image_kind(b"<html>...."), None);
    }

    #[test]
    fn import_slot_lifecycle() {
        let base = temp_base("import");
        let m = create_inner(&base, "测试").unwrap();

        // 非法槽位
        assert!(import_inner(&base, &m.id, "angry", &PathBuf::from("x")).is_err());

        // 真 PNG（512 正方）
        let png = base.join("src.png");
        fs::write(&png, png_bytes()).unwrap();
        let m = import_inner(&base, &m.id, "calm", &png).unwrap();
        assert_eq!(m.slots.get("calm").unwrap(), "calm.png");
        assert!(skins_dir(&base).join(&m.id).join("calm.png").exists());

        // 同槽位换图：旧文件清掉
        let png2 = base.join("src2.png");
        fs::write(&png2, png_bytes_sized(256, 256)).unwrap();
        let m = import_inner(&base, &m.id, "calm", &png2).unwrap();
        assert_eq!(m.slots.get("calm").unwrap(), "calm.png");

        // 假 PNG（文本改名 .png）→ face_bad_image
        let fake = base.join("fake.png");
        fs::write(&fake, b"not an image at all..........").unwrap();
        let err = import_inner(&base, &m.id, "proud", &fake).unwrap_err();
        assert!(err.starts_with("face_bad_image"), "err: {err}");

        // 非正方 → face_bad_aspect
        let wide = base.join("wide.png");
        fs::write(&wide, png_bytes_sized(512, 400)).unwrap();
        let err = import_inner(&base, &m.id, "proud", &wide).unwrap_err();
        assert!(err.starts_with("face_bad_aspect"), "err: {err}");

        // 边长过小
        let tiny = base.join("tiny.png");
        fs::write(&tiny, png_bytes_sized(64, 64)).unwrap();
        let err = import_inner(&base, &m.id, "proud", &tiny).unwrap_err();
        assert!(err.starts_with("face_too_small"), "err: {err}");

        // 边长过大
        let huge = base.join("huge.png");
        fs::write(&huge, png_bytes_sized(2048, 2048)).unwrap();
        let err = import_inner(&base, &m.id, "proud", &huge).unwrap_err();
        assert!(err.starts_with("face_too_big"), "err: {err}");

        // 字节超限
        let big = base.join("big2.png");
        let mut content = png_bytes();
        content.extend(std::iter::repeat(0u8).take((2 * 1024 * 1024 + 1) as usize));
        fs::write(&big, content).unwrap();
        let err = import_inner(&base, &m.id, "proud", &big).unwrap_err();
        assert!(err.starts_with("face_too_large"), "err: {err}");

        // clear_slot：文件删除 + manifest 置空
        let m = clear_slot_inner(&base, &m.id, "calm").unwrap();
        assert!(!m.slots.contains_key("calm"));
        assert!(!skins_dir(&base).join(&m.id).join("calm.png").exists());
        // 再 clear 已空槽位：幂等
        clear_slot_inner(&base, &m.id, "calm").unwrap();
    }

    #[test]
    fn image_dims_and_validate() {
        assert_eq!(
            read_image_dims(&png_bytes_sized(512, 512)),
            Some((512, 512))
        );
        assert!(validate_image_dims(512, 512).is_ok());
        assert!(validate_image_dims(256, 256).is_ok());
        assert!(validate_image_dims(1024, 1024).is_ok());
        assert!(validate_image_dims(512, 500).is_err());
        assert!(validate_image_dims(128, 128).is_err());
        assert!(validate_image_dims(2048, 2048).is_err());
    }

    #[test]
    fn delete_removes_dir() {
        let base = temp_base("delete");
        let m = create_inner(&base, "删除我").unwrap();
        delete_inner(&base, &m.id).unwrap();
        assert!(!skins_dir(&base).join(&m.id).exists());
        assert!(list_inner(&base).unwrap().is_empty());
        // 删不存在 → unknown
        assert!(delete_inner(&base, &m.id).is_err());
    }

    #[test]
    fn list_tolerates_corrupt_manifest() {
        let base = temp_base("corrupt");
        let m = create_inner(&base, "好的").unwrap();
        // 造一个坏目录
        let bad = skins_dir(&base).join("c-bbbbbbbb");
        fs::create_dir_all(&bad).unwrap();
        fs::write(bad.join("manifest.json"), "not json").unwrap();
        let all = list_inner(&base).unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].id, m.id);
    }

    #[test]
    fn migrate_lifts_legacy_double_nesting() {
        let base = temp_base("migrate");
        let root = base.join("face_skins");
        // 造 legacy 双层：face_skins/face_skins/c-aaaaaaaa/manifest.json
        let legacy = root.join("face_skins").join("c-aaaaaaaa");
        fs::create_dir_all(&legacy).unwrap();
        fs::write(
            legacy.join("manifest.json"),
            r#"{"id":"c-aaaaaaaa","name":"旧数据","created_at":1,"slots":{}}"#,
        )
        .unwrap();
        // 幂等调用（skins_base 同款入口）
        migrate_legacy_nesting(&base);
        migrate_legacy_nesting(&base);
        // 上提到一层，legacy 空壳被删除
        assert!(root.join("c-aaaaaaaa").join("manifest.json").exists());
        assert!(!root.join("face_skins").exists());
        // 迁移后 inner 函数能在正确路径读到它
        let all = list_inner(&base).unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].id, "c-aaaaaaaa");
        // 目标位已有同名目录 → 冲突残留保留，legacy 不删
        let legacy2 = root.join("face_skins").join("c-bbbbbbbb");
        fs::create_dir_all(&root.join("c-bbbbbbbb")).unwrap();
        fs::create_dir_all(&legacy2).unwrap();
        fs::write(legacy2.join("manifest.json"), "{}").unwrap();
        migrate_legacy_nesting(&base);
        assert!(legacy2.exists(), "冲突时 legacy 残留不吞数据");
    }
