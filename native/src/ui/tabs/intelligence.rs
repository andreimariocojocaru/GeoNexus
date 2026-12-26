use super::*;

#[allow(clippy::too_many_arguments)]
pub(crate) fn intel_kpi_card(
    ui: &mut egui::Ui,
    label: &str,
    value: &str,
    detail: &str,
    color: egui::Color32,
) {
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(label)
                    .font(crate::theme::font_ui_bold(ui.ctx(), 11.0))
                    .color(crate::theme::TEXT_MUTED),
            );
            ui.label(
                egui::RichText::new(value)
                    .font(crate::theme::font_ui_bold(ui.ctx(), 18.0))
                    .color(color),
            );
            if !detail.is_empty() {
                ui.label(
                    egui::RichText::new(detail)
                        .size(11.5)
                        .color(crate::theme::TEXT_SECONDARY),
                );
            }
        });
}

pub(crate) fn draw_tab_intelligence(
    ui: &mut egui::Ui,
    selected: Option<&Nation>,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
) {
    let is_gov = world.5.player_government;
    let Some(agency) = world.3.agency(player_iso()).cloned() else {
        egui::Frame::new()
            .fill(crate::theme::BG_CARD)
            .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
            .corner_radius(egui::CornerRadius::same(10))
            .inner_margin(egui::Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    egui::RichText::new("Nessuna agenzia di intelligence attiva")
                        .size(12.5)
                        .strong()
                        .color(crate::theme::TEXT_PRIMARY),
                );
                ui.label(
                    egui::RichText::new(
                        "I servizi di sicurezza non sono ancora stati inizializzati per questa nazione.",
                    )
                    .size(11.0)
                    .color(crate::theme::TEXT_MUTED),
                );
            });
        return;
    };

    // AI-generated National Intelligence Operations Center header illustration.
    crate::artwork::draw_header_banner(
        ui,
        crate::artwork::ArtKey::IntelBanner,
        118.0,
        "SERVIZI SEGRETI & CONTROSPIONAGGIO",
        &format!(
            "{} · Postura {} · {:.0}/100 IP operativi",
            agency.budget_level.label(),
            agency.posture.label(),
            agency.intel_points().floor()
        ),
        crate::theme::ACCENT_STEEL,
    );
    ui.add_space(6.0);

    // Foreign target dossier card (#55): always populated whenever any foreign
    // nation is selected so selecting a foreign country never leaves Intelligence
    // empty or disconnected from the map selection.
    let mut pending_target_op: Option<(String, crate::intel::OpKind)> = None;
    let mut pending_target_assign: Option<(String, String)> = None;
    if let Some(target_nation) = selected.filter(|n| n.iso_num != player_iso()) {
        let summary = agency.target_summary(&target_nation.iso_num);
        let relation = world.3.relation(player_iso(), &target_nation.iso_num);
        let sanctioned = world
            .3
            .sanctions_against(player_iso(), &target_nation.iso_num);
        let (capital, treasury) = player_nation(economies)
            .map(|p| (p.political_capital, p.treasury_b))
            .unwrap_or((0.0, -30.0));
        egui::Frame::new()
            .fill(crate::theme::BG_CARD)
            .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_STRONG))
            .corner_radius(egui::CornerRadius::same(10))
            .inner_margin(egui::Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 7.0;
                    crate::flags::draw_flag(ui, &target_nation.iso_num, 18.0);
                    ui.label(
                        egui::RichText::new(format!("Dossier Estero · {}", target_nation.name))
                            .font(crate::theme::font_ui_bold(ui.ctx(), 15.0))
                            .color(crate::theme::ACCENT_BRASS),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let status_text = if summary.compromised {
                            "Rete compromessa"
                        } else if summary.has_network {
                            "Rete attiva"
                        } else {
                            "Nessuna cellula"
                        };
                        let status_color = if summary.compromised {
                            crate::theme::TEXT_DANGER
                        } else if summary.has_network {
                            crate::theme::TEXT_OK
                        } else {
                            crate::theme::TEXT_MUTED
                        };
                        ui.label(
                            egui::RichText::new(status_text)
                                .size(10.0)
                                .strong()
                                .color(status_color),
                        );
                    });
                });
                ui.add_space(5.0);
                ui.columns(3, |cols| {
                    intel_kpi_card(
                        &mut cols[0],
                        "INFILTRAZIONE",
                        &format!("{:.0}%", summary.infiltration_pct.round()),
                        if summary.has_network {
                            "Cellula presente"
                        } else {
                            "Non infiltrata"
                        },
                        if summary.infiltration_pct >= 40.0 {
                            crate::theme::ACCENT_EMERALD
                        } else {
                            crate::theme::ACCENT_STEEL
                        },
                    );
                    intel_kpi_card(
                        &mut cols[1],
                        "DOSSIER",
                        &format!("{:.0}%", summary.dossier_pct.round()),
                        if summary.dossier_pct > 0.0 {
                            "Dati raccolti"
                        } else {
                            "Vuoto"
                        },
                        crate::theme::ACCENT_BRASS,
                    );
                    intel_kpi_card(
                        &mut cols[2],
                        "COPERTURA",
                        &format!("{:.0}%", summary.cover_pct.round()),
                        &format!("Rel. {:+.0}", relation),
                        if summary.compromised {
                            crate::theme::ACCENT_CRIMSON
                        } else {
                            crate::theme::TEXT_PRIMARY
                        },
                    );
                });
                ui.add_space(5.0);
                if !summary.has_network && summary.dossier_pct <= 0.0 {
                    ui.label(
                        egui::RichText::new(format!(
                            "Nessuna informazione raccolta su {}. Avvia un'infiltrazione o assegna un agente per aprire il dossier.",
                            target_nation.name
                        ))
                        .size(10.5)
                        .color(crate::theme::TEXT_MUTED),
                    );
                } else if sanctioned {
                    ui.label(
                        egui::RichText::new(format!(
                            "Sanzioni attive verso {} · {} operazioni coperte in corso.",
                            target_nation.name, summary.active_ops
                        ))
                        .size(10.5)
                        .color(crate::theme::ACCENT_AMBER),
                    );
                }
                if is_gov {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        for kind in [
                            crate::intel::OpKind::InfiltrateNetwork,
                            crate::intel::OpKind::ExtractDossier,
                        ] {
                            let (cost_ip, cost_b, cost_cp, min_inf, min_dos, dur) = kind.ui_cost();
                            let can_run = agency.intel_points() >= cost_ip
                                && capital >= cost_cp
                                && treasury > -30.0;
                            let btn = theme::button_enabled(
                                ui,
                                kind.label(),
                                ButtonVariant::Secondary,
                                ButtonSize::Small,
                                can_run,
                            )
                            .on_hover_text(format!(
                                "{cost_ip:.0} IP · ${cost_b:.1}B · {cost_cp:.0} CP · {dur}g (req. inf {min_inf:.0}%, dossier {min_dos:.0}%)"
                            ));
                            if btn.clicked() && can_run {
                                pending_target_op = Some((target_nation.iso_num.clone(), kind));
                            }
                        }
                        if let Some(ready_agent) =
                            agency.agent_cards().into_iter().find(|c| c.ready)
                        {
                            if theme::button(
                                ui,
                                "Schiera Agente",
                                ButtonVariant::Primary,
                                ButtonSize::Small,
                            )
                            .on_hover_text(format!(
                                "Assegna {} in {}",
                                ready_agent.label, target_nation.name
                            ))
                            .clicked()
                            {
                                pending_target_assign =
                                    Some((target_nation.iso_num.clone(), ready_agent.id));
                            }
                        }
                    });
                }
            });
        ui.add_space(6.0);
    }

    if !is_gov {
        egui::Frame::new()
            .fill(crate::theme::AMBER_SOFT)
            .stroke(egui::Stroke::new(1.0, crate::theme::ACCENT_AMBER))
            .corner_radius(egui::CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    egui::RichText::new(
                        "Ruolo Opposizione: puoi consultare lo stato dei servizi e i dossier esistenti, ma budget, reclutamento e operazioni coperte sono riservati al Governo.",
                    )
                    .size(10.5)
                    .color(crate::theme::ACCENT_AMBER),
                );
            });
        ui.add_space(6.0);
    }

    ui.columns(4, |columns| {
        intel_kpi_card(
            &mut columns[0],
            "IP DISPONIBILI",
            &format!("{:.0}/100", agency.intel_points().floor()),
            "",
            crate::theme::ACCENT_BRASS,
        );
        intel_kpi_card(
            &mut columns[1],
            "AGENTI",
            &format!("{}/6", agency.agent_count()),
            "",
            crate::theme::TEXT_PRIMARY,
        );
        intel_kpi_card(
            &mut columns[2],
            "BUDGET",
            agency.budget_level.label(),
            &format!(
                "{:.1} mld/mese · +{:.0} IP/m",
                agency.budget_level.monthly_cost(),
                agency.budget_level.monthly_points()
            ),
            crate::theme::ACCENT_STEEL,
        );
        intel_kpi_card(
            &mut columns[3],
            "POSTURA",
            agency.posture.label(),
            "Controspionaggio",
            crate::theme::TEXT_PRIMARY,
        );
    });
    ui.add_space(6.0);
    let mut pending_budget: Option<crate::intel::BudgetLevel> = None;
    let mut pending_posture: Option<crate::intel::Posture> = None;
    let mut pending_sweep = false;
    let mut pending_recruit = false;
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("BUDGET OPERATIVO DEI SERVIZI")
                    .font(crate::theme::font_ui_bold(ui.ctx(), 14.0))
                    .color(crate::theme::ACCENT_BRASS),
            );
            ui.add(
                egui::Label::new(
                    egui::RichText::new(
                        "Finanzia la raccolta di Punti Intelligence (IP) ogni mese dal Tesoro: più alto è il budget, più IP accumuli per infiltrare reti estere, estrarre dossier riservati e reclutare nuovi agenti.",
                    )
                    .size(12.5)
                    .color(crate::theme::TEXT_SECONDARY),
                )
                .wrap(),
            );
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
                for level in crate::intel::BudgetLevel::ALL {
                    let active = agency.budget_level == level;
                    let btn_label = format!(
                        "{} (${:.1}B · +{:.0} IP)",
                        level.label(),
                        level.monthly_cost(),
                        level.monthly_points()
                    );
                    let response = theme::segmented_button(ui, &btn_label, active, is_gov)
                        .on_hover_text(format!(
                            "{}: costa {:.1} mld $/mese e genera +{:.0} Punti Intelligence al mese",
                            level.label(),
                            level.monthly_cost(),
                            level.monthly_points()
                        ));
                    if response.clicked() && is_gov {
                        pending_budget = Some(level);
                    }
                }
            });
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("POSTURA DI CONTROSPIONAGGIO")
                    .font(crate::theme::font_ui_bold(ui.ctx(), 14.0))
                    .color(crate::theme::ACCENT_BRASS),
            );
            let posture_explain = match agency.posture {
                crate::intel::Posture::Passive => {
                    "Attuale — Passiva: controlli minimi. Nessun attrito diplomatico, ma reti estere e sabotaggi passano più facilmente."
                }
                crate::intel::Posture::Vigilant => {
                    "Attuale — Vigilante: equilibrio tra sicurezza interna (protegge rete elettrica e dossier) e normali relazioni diplomatiche."
                }
                crate::intel::Posture::Lockdown => {
                    "Attuale — Allerta: controlli serrati che smantellano le cellule straniere e abbattono il rischio di sabotaggi cyber ed energetici."
                }
            };
            ui.add(
                egui::Label::new(
                    egui::RichText::new(posture_explain)
                        .size(12.5)
                        .color(crate::theme::TEXT_SECONDARY),
                )
                .wrap(),
            );
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
                for posture in crate::intel::Posture::ALL {
                    let active = agency.posture == posture;
                    if theme::segmented_button(ui, posture.label(), active, is_gov).clicked()
                        && is_gov
                    {
                        pending_posture = Some(posture);
                    }
                }
            });
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("AZIONI DIRETTE CONTROSPIONAGGIO & RECLUTAMENTO")
                    .font(crate::theme::font_ui_bold(ui.ctx(), 12.5))
                    .color(crate::theme::TEXT_SECONDARY),
            );
            ui.add(
                egui::Label::new(
                    egui::RichText::new(
                        "• Rastrella (12 IP): operazione interna immediata per scoprire ed espellere spie straniere nel tuo Paese.\n• Recluta Agente (15 IP · $0.4B): aggiunge un nuovo agente schierabile all'estero (max 6).",
                    )
                    .size(12.5)
                    .color(crate::theme::TEXT_MUTED),
                )
                .wrap(),
            );
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let can_sweep = is_gov && agency.intel_points() >= 12.0;
                let sweep = theme::button_enabled(
                    ui,
                    "Rastrella Spie (12 IP)",
                    ButtonVariant::Secondary,
                    ButtonSize::Medium,
                    can_sweep,
                )
                .on_hover_text(if !is_gov {
                    "Riservato al Governo"
                } else if agency.intel_points() >= 12.0 {
                    "Rastrellamento controspionaggio: 12 IP · disponibile ogni 30 giorni"
                } else {
                    "Servono 12 IP per il rastrellamento"
                });
                if sweep.clicked() && can_sweep {
                    pending_sweep = true;
                }
                let can_recruit =
                    is_gov && agency.intel_points() >= 15.0 && agency.agent_count() < 6;
                let recruit = theme::button_enabled(
                    ui,
                    "Recluta Agente (15 IP)",
                    ButtonVariant::Emerald,
                    ButtonSize::Medium,
                    can_recruit,
                )
                .on_hover_text(if !is_gov {
                    "Riservato al Governo"
                } else if agency.agent_count() >= 6 {
                    "Organico completo: massimo 6 agenti"
                } else if agency.intel_points() >= 15.0 {
                    "Recluta un nuovo agente: 15 IP · $0.4B · massimo 6 agenti"
                } else {
                    "Servono 15 IP per reclutare un agente"
                });
                if recruit.clicked() && can_recruit {
                    pending_recruit = true;
                }
            });
        });
    ui.add_space(6.0);
    // Active covert operations & networks summary
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                crate::icons::icon(ui, Icon::Eye, 16.0, crate::theme::ACCENT_BRASS);
                ui.label(
                    egui::RichText::new(format!(
                        "Operazioni Coperte & Reti Estere ({} op. · {} reti)",
                        agency.operations.len(),
                        agency.active_network_targets().len()
                    ))
                    .font(crate::theme::font_ui_bold(ui.ctx(), 14.5))
                    .color(crate::theme::TEXT_PRIMARY),
                );
            });
            ui.add_space(4.0);
            let networks = agency.active_network_targets();
            if agency.operations.is_empty() && networks.is_empty() {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(
                            "Nessuna operazione coperta o rete estera attiva. Clicca su una nazione straniera sulla mappa per aprire il suo Dossier Estero e avviare infiltrazioni o estrazioni di dati.",
                        )
                        .size(13.5)
                        .color(crate::theme::TEXT_SECONDARY),
                    )
                    .wrap(),
                );
            } else {
                for op in &agency.operations {
                    let target_name =
                        crate::economy::nation_name(&op.target).unwrap_or(op.target.as_str());
                    ui.horizontal(|ui| {
                        crate::flags::draw_flag(ui, &op.target, 15.0);
                        ui.label(
                            egui::RichText::new(format!(
                                "{} → {} ({} giorni rimanenti)",
                                op.kind.label(),
                                target_name,
                                op.days_left
                            ))
                            .font(crate::theme::font_ui_bold(ui.ctx(), 13.5))
                            .color(crate::theme::TEXT_PRIMARY),
                        );
                    });
                }
                for (iso, summary) in networks.iter().take(6) {
                    let name = crate::economy::nation_name(iso).unwrap_or(iso.as_str());
                    ui.horizontal(|ui| {
                        crate::flags::draw_flag(ui, iso, 15.0);
                        ui.label(
                            egui::RichText::new(format!(
                                "{name}: infiltrazione {:.0}% · dossier {:.0}%",
                                summary.infiltration_pct, summary.dossier_pct
                            ))
                            .size(13.5)
                            .color(crate::theme::TEXT_SECONDARY),
                        );
                    });
                }
            }
        });
    ui.add_space(6.0);
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                crate::icons::icon(ui, Icon::Users, 16.0, crate::theme::ACCENT_BRASS);
                ui.label(
                    egui::RichText::new(format!(
                        "Organico Agenti Operativi ({}/6)",
                        agency.agent_count()
                    ))
                    .font(crate::theme::font_ui_bold(ui.ctx(), 14.5))
                    .color(crate::theme::TEXT_PRIMARY),
                );
            });
            ui.add_space(4.0);
            let cards = agency.agent_cards();
            if cards.is_empty() {
                ui.label(
                    egui::RichText::new(
                        "Nessun agente operativo. Clicca \"Recluta Agente\" qui sopra (15 IP · $0.4B).",
                    )
                    .size(13.5)
                    .color(crate::theme::TEXT_SECONDARY),
                );
            }
            for card in &cards {
                egui::Frame::new()
                    .fill(crate::theme::ROW_DARK_BG)
                    .stroke(egui::Stroke::new(1.0, crate::theme::ROW_DARK_BORDER))
                    .corner_radius(egui::CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                egui::RichText::new(&card.label)
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 14.0))
                                    .color(crate::theme::ACCENT_BRASS),
                            );
                            ui.label(
                                egui::RichText::new(card.status)
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 13.0))
                                    .color(intel_status_color(card.status)),
                            );
                            if let Some(assigned) = &card.assigned {
                                let name = crate::economy::nation_name(assigned)
                                    .unwrap_or(assigned.as_str());
                                ui.label(
                                    egui::RichText::new(format!("→ schierato in {name}"))
                                        .size(13.0)
                                        .color(crate::theme::TEXT_SECONDARY),
                                );
                            }
                        });
                    });
            }
        });
    if let Some((target, kind)) = pending_target_op {
        notice.message = run_intel_op(
            &mut world.3,
            &world.2,
            &world.5,
            clock,
            economies,
            &target,
            kind,
        );
    }
    if let Some((target, agent_id)) = pending_target_assign {
        notice.message = run_intel_assign(&mut world.3, &world.5, economies, &target, &agent_id);
    }
    if let Some(level) = pending_budget {
        notice.message = run_intel_budget(&mut world.3, &world.5, economies, level);
    }
    if let Some(posture) = pending_posture {
        notice.message = run_intel_posture(&mut world.3, &world.5, economies, posture);
    }
    if pending_sweep {
        notice.message = run_intel_sweep(&mut world.3, &world.5, clock, economies);
    }
    if pending_recruit {
        notice.message = run_intel_recruit(&mut world.3, &world.5, clock, economies);
    }
}
