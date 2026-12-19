//! Atomic checkpoint layer: edit.beginCheckpoint / commit / rollback.
//! Verify: begin → edits → rollback restores exact prior state with zero leftover undo entries;
//! begin → edits → commit folds all edits into ONE undoable step.

use serde_json::{Value, json};

use crate::Session;

fn demo() -> Session {
    let mut s = Session::default();
    s.execute("file.openDemoProject", json!({})).unwrap();
    s
}

/// Count top-level bins in the project root.
fn bin_count(s: &Session) -> usize {
    s.project.root.children.len()
}

/// Run beginCheckpoint → 2 bins → rollback: exact prior state restored, undo stack unchanged.
#[test]
fn checkpoint_rollback_restores_exact_state() {
    let mut s = demo();
    let before_bins = bin_count(&s);
    let before_undo = s.history.undo.len();

    // Begin checkpoint
    let id = s
        .execute("edit.beginCheckpoint", json!({"label": "my checkpoint"}))
        .unwrap()
        .get("checkpoint_id")
        .unwrap()
        .as_str()
        .unwrap()
        .to_string();
    assert!(!id.is_empty(), "checkpoint id must be non-empty");

    // Make two edits
    s.execute("file.newBin", json!({"name": "Bin A"})).unwrap();
    s.execute("file.newBin", json!({"name": "Bin B"})).unwrap();
    assert_eq!(bin_count(&s), before_bins + 2, "two bins added");

    // Rollback restores exact pre-checkpoint state
    s.execute("edit.rollbackCheckpoint", json!({"checkpoint_id": &id}))
        .unwrap();
    assert_eq!(bin_count(&s), before_bins, "bins removed by rollback");
    assert_eq!(
        s.history.undo.len(),
        before_undo,
        "undo stack unchanged after rollback (zero leftover entries)"
    );
    assert_eq!(s.history.redo.len(), 0, "redo stack cleared after rollback");

    // Checkpoint is consumed
    assert!(
        s.execute("edit.rollbackCheckpoint", json!({"checkpoint_id": &id}))
            .is_err(),
        "rolled-back checkpoint cannot be reused"
    );
}

/// Run beginCheckpoint → 2 edits → commit folds into ONE undo step; one edit.undo reverts both.
#[test]
fn checkpoint_commit_folds_edits_into_one_undo() {
    let mut s = demo();
    let before_bins = bin_count(&s);

    // Begin checkpoint
    let id = s
        .execute("edit.beginCheckpoint", json!({}))
        .unwrap()
        .get("checkpoint_id")
        .unwrap()
        .as_str()
        .unwrap()
        .to_string();
    assert!(!id.is_empty(), "checkpoint id must be non-empty");

    // Make two edits
    s.execute("file.newBin", json!({"name": "Bin A"})).unwrap();
    s.execute("file.newBin", json!({"name": "Bin B"})).unwrap();
    assert_eq!(bin_count(&s), before_bins + 2, "two bins added");

    // Commit folds both edits into ONE undo step
    s.execute("edit.commitCheckpoint", json!({"checkpoint_id": &id}))
        .unwrap();

    // Checkpoint is consumed
    assert!(
        s.execute("edit.commitCheckpoint", json!({"checkpoint_id": &id}))
            .is_err(),
        "committed checkpoint cannot be reused"
    );

    // One undo reverts BOTH bins at once (they were folded into one step)
    let label = s.execute("edit.undo", json!({})).unwrap();
    assert_eq!(label["undone"], "Checkpoint commit: checkpoint-0");
    assert_eq!(bin_count(&s), before_bins, "both bins reverted by single undo");

    // Nothing left to undo from the checkpoint
    assert!(
        s.execute("edit.undo", json!({})).is_err() || bin_count(&s) == before_bins,
        "no more checkpoint edits to undo"
    );
}

/// beginCheckpoint without arguments uses a default label.
#[test]
fn checkpoint_default_label() {
    let mut s = demo();
    let id = s
        .execute("edit.beginCheckpoint", json!({}))
        .unwrap()
        .get("checkpoint_id")
        .unwrap()
        .as_str()
        .unwrap()
        .to_string();
    assert!(id.starts_with("checkpoint-"), "checkpoint id starts with 'checkpoint-'");

    s.execute("edit.rollbackCheckpoint", json!({"checkpoint_id": &id}))
        .unwrap();
}

/// Unknown checkpoint id returns an error.
#[test]
fn checkpoint_unknown_id_errors() {
    let mut s = demo();
    assert!(
        s.execute("edit.commitCheckpoint", json!({"checkpoint_id": "nope"}))
            .is_err(),
        "commit with unknown id errors"
    );
    assert!(
        s.execute("edit.rollbackCheckpoint", json!({"checkpoint_id": "nope"}))
            .is_err(),
        "rollback with unknown id errors"
    );
}

/// timeline.summary returns compact read-only summary.
#[test]
fn timeline_summary_readonly() {
    let mut s = demo();
    let active = s.state.active_sequence.expect("demo project has a sequence");
    let summary = s
        .execute("timeline.summary", json!({"item": active.0}))
        .unwrap();
    assert_eq!(summary["sequence"], active.0);
    assert!(summary["duration_ticks"].is_number());
    assert!(summary["frame_rate"].is_number());
    assert!(summary["video_tracks"].is_number());
    assert!(summary["audio_tracks"].is_number());
    assert!(summary["playhead_ticks"].is_number());
}
