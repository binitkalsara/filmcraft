//! Keep/Rollback preview overlay: shows when an atomic checkpoint
//! (`edit.beginCheckpoint`) is active and offers Keep / Rollback actions.
//! Draws on top of the frame with a subtle tint so the user knows edits
//! are staged and awaiting a decision.

use serde_json::json;

use crate::FilmcraftApp;

/// Show the checkpoint preview overlay when a checkpoint is active.
pub(crate) fn show(app: &mut FilmcraftApp, ctx: &egui::Context) {
    // Find the most recent active checkpoint (removed on commit/rollback).
    let Some((id, data)) = app.session.checkpoints.iter().next() else {
        return;
    };
    let id = id.clone();
    let label = data.label.clone();
    let undo_len = data.undo_len;

    let edits_since = app
        .session
        .history
        .undo
        .len()
        .saturating_sub(undo_len);

    egui::Area::new(egui::Id::unique("checkpoint_preview"))
        .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -40.0])
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(egui::Color32::from_black_alpha(100))
                .stroke(egui::Stroke::new(1.0, egui::Color32::from_white_alpha(60)))
                .inner_margin(16.0)
                .show(ui, |ui| {
                    ui.set_width(260.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new("Checkpoint Active")
                                .strong()
                                .size(13.0)
                                .color(egui::Color32::WHITE),
                        );
                        ui.label(
                            egui::RichText::new(&label)
                                .size(11.0)
                                .color(egui::Color32::from_gray(220)),
                        );
                        ui.label(
                            egui::RichText::new(format!("{edits_since} edit(s) staged"))
                                .size(10.5)
                                .color(egui::Color32::from_gray(150)),
                        );
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = egui::vec2(8.0, 0.0);
                            if ui.button(egui::RichText::new("Keep").strong()).clicked() {
                                let _ = app.session.execute(
                                    "edit.commitCheckpoint",
                                    json!({"checkpoint_id": id}),
                                );
                            }
                            if ui.button("Rollback").clicked() {
                                let _ = app.session.execute(
                                    "edit.rollbackCheckpoint",
                                    json!({"checkpoint_id": id}),
                                );
                            }
                        });
                    });
                });
        });
}
