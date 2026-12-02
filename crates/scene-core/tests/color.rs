use scene_core::*;

#[test]
fn output_defaults_are_reversible_without_touching_artwork_or_ids() {
    let mut d = Document::new("Color", 320, 240).unwrap();
    let before = d.clone();
    let mut h = History::default();
    let settings = ColorOutput {
        profile: OutputProfile::DisplayP3,
        format: ImageFormat::Exr32,
    };
    h.execute(&mut d, "Output", Edit::SetColorOutput(settings))
        .unwrap();
    assert_eq!(d.color_output, settings);
    assert_eq!(d.ids, before.ids);
    assert_eq!(d.root, before.root);
    h.undo(&mut d).unwrap();
    assert_eq!(d, before);
    h.redo(&mut d).unwrap();
    assert_eq!(d.color_output, settings);
    d.validate().unwrap();
}

#[test]
fn unknown_profile_or_format_is_rejected_by_the_schema() {
    assert!(serde_json::from_str::<ColorOutput>(r#"{"profile":"HDR","format":"Png8"}"#).is_err());
    assert!(serde_json::from_str::<ColorOutput>(r#"{"profile":"Srgb","format":"Jpeg"}"#).is_err());
}
