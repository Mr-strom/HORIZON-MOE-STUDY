use horizon_core::{completion::*, controller::Controller, repository::JsonRepository};
#[test]
fn finish_metadata_is_bounded_and_not_guessed_from_token_count() {
    let mut reason = None;
    for raw in [
        serde_json::json!({}),
        serde_json::json!({"choices":[{"finish_reason":null}]}),
    ] {
        merge_finish_reason(&mut reason, &raw).unwrap();
    }
    assert!(reason.is_none());
    let metrics = serde_json::json!({"usage":{"completion_tokens":128}});
    assert!(Completion::from_metrics(Some(&metrics), 128)
        .finish_reason
        .is_none());
    assert!(Completion::from_metrics(
        Some(&serde_json::json!({"usage":{"completion_tokens":u64::MAX}})),
        128
    )
    .output_tokens
    .is_none());
    merge_finish_reason(
        &mut reason,
        &serde_json::json!({"choices":[{"finish_reason":"length"}]}),
    )
    .unwrap();
    assert_eq!(reason.as_deref(), Some("length"));
    assert!(merge_finish_reason(
        &mut reason,
        &serde_json::json!({"choices":[{"finish_reason":"stop"}]})
    )
    .is_err());
    for raw in [serde_json::json!(4), serde_json::json!("x".repeat(65))] {
        assert!(merge_finish_reason(
            &mut None,
            &serde_json::json!({"choices":[{"finish_reason":raw}]})
        )
        .is_err());
    }
}
#[test]
fn selected_limits_and_finish_reason_survive_persistence_without_changing_legacy() {
    let directory =
        std::env::temp_dir().join(format!("horizon-completion-{}", horizon_core::domain::id()));
    let mut c = Controller::open(Box::new(JsonRepository {
        directory: directory.clone(),
    }))
    .unwrap();
    let id = c.create_session().unwrap();
    let (g, _) = c.begin(&id, "fixture only", "quick", "mock").unwrap();
    let evidence = Completion {
        finish_reason: Some("length".into()),
        output_limit: 256,
        output_tokens: Some(256),
    };
    c.finish_with_completion(&g.request_id, "partial", "complete", Some(evidence.clone()))
        .unwrap();
    drop(c);
    let c = Controller::open(Box::new(JsonRepository { directory })).unwrap();
    assert_eq!(c.state.sessions[0].messages[1].completion, Some(evidence));
    let mut json = serde_json::to_value(&c.state).unwrap();
    json["sessions"][0]["messages"][1]
        .as_object_mut()
        .unwrap()
        .remove("completion");
    let legacy: horizon_core::domain::Snapshot = serde_json::from_value(json).unwrap();
    assert!(legacy.sessions[0].messages[1].completion.is_none());
    for n in [128, 256, 384] {
        assert!(valid_chat_limit(n));
    }
    for n in [0, 129, 385, u32::MAX] {
        assert!(!valid_chat_limit(n));
    }
}
#[cfg(windows)]
#[test]
fn chosen_real_limit_is_attached_to_the_ticket_not_generic_settings() {
    let directory =
        std::env::temp_dir().join(format!("horizon-limits-{}", horizon_core::domain::id()));
    let mut c = Controller::open(Box::new(JsonRepository { directory })).unwrap();
    let mut model = horizon_core::domain::ModelRecord::demo();
    model.id = horizon_core::inference::MODEL_ID.into();
    model.sha256 = Some(horizon_core::inference::MODEL_SHA.into());
    c.state.models.push(model);
    for limit in [128, 256, 384] {
        let id = c.create_session().unwrap();
        let g = c
            .begin_real_with_limit(
                &id,
                "fixture ticket; no load",
                "quick",
                horizon_core::inference::MODEL_ID,
                limit,
            )
            .unwrap();
        assert_eq!(g.max_output_tokens, limit);
        assert_eq!(c.active.as_ref().unwrap().max_output_tokens, limit);
        c.finish(&g.request_id, "ticket only", "complete").unwrap();
    }
    assert!(c
        .begin_real_with_limit(
            "none",
            "test",
            "quick",
            horizon_core::inference::MODEL_ID,
            129
        )
        .is_err());
}
