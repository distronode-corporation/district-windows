// SPDX-FileCopyrightText: Distronode Corporation
//
// SPDX-License-Identifier: Apache-2.0

//! The values the core writes the French way since district-core-rust 4.0.0
//! (a call's length, a price in its currency, a chart's days), as they reach
//! the screens. The snapshots pin the English, which these leave unchanged.

use district_l10n::{Locale, with_locale};

use super::*;

/// The JSON of case `name`'s screen, rendered in `locale`, with each
/// no-break space read as a space.
fn screen_in(locale: Locale, name: &str) -> String {
    let (_, session) = cases()
        .into_iter()
        .find(|(case, _)| *case == name)
        .unwrap_or_else(|| panic!("no case {name}"));
    with_locale(locale, || {
        serde_json::to_string(&screen_view(&session.model))
    })
    .unwrap()
    .replace('\u{a0}', " ")
}

/// The overview's average call is the core's French form of its seconds, not
/// the service's English label.
#[test]
fn the_overviews_average_call_is_written_the_french_way() {
    let french = screen_in(Locale::FrCa, "overview-loaded-finish-setup");
    assert!(french.contains("\"3 min 12 s\""), "{french}");
    assert!(!french.contains("3m 12s"), "{french}");
    let english = screen_in(Locale::En, "overview-loaded-finish-setup");
    assert!(english.contains("\"3m 12s\""), "{english}");
}

#[test]
fn a_call_row_gives_its_length_the_french_way() {
    let french = screen_in(Locale::FrCa, "calls-loaded");
    assert!(french.contains("1 min 5 s"), "{french}");
    assert!(french.contains("2 min 34 s"), "{french}");
    let english = screen_in(Locale::En, "calls-loaded");
    assert!(english.contains("1m 5s") && !english.contains("1 min 5 s"));
}

#[test]
fn a_subscription_and_an_invoice_name_their_currency_in_french() {
    let french = screen_in(Locale::FrCa, "billing-ready");
    // The fixture's subscription and paid invoice are 249 US dollars.
    assert_eq!(french.matches("\"249,00 $ US\"").count(), 2, "{french}");
    assert_eq!(french.matches("\"15,00 $ US\"").count(), 2, "{french}");
    let english = screen_in(Locale::En, "billing-ready");
    assert_eq!(english.matches("\"$249.00\"").count(), 2, "{english}");
}

#[test]
fn the_calls_per_day_chart_names_its_days_in_french() {
    let french = screen_in(Locale::FrCa, "analytics-loaded");
    assert!(french.contains("\"axis_start\":\"9 août\""), "{french}");
    assert!(french.contains("\"axis_end\":\"15 août\""), "{french}");
    let english = screen_in(Locale::En, "analytics-loaded");
    assert!(english.contains("\"axis_start\":\"Aug 9\""), "{english}");
}

/// A support request's status is the core's label in the app's language,
/// in the list and on the request, never the desk's own word.
#[test]
fn a_support_requests_status_is_labelled_in_french() {
    let french = screen_in(Locale::FrCa, "support-loaded");
    assert!(french.contains("\"status\":\"En cours\""), "{french}");
    assert!(french.contains("\"status\":\"Terminée\""), "{french}");
    assert!(!french.contains("In Progress"), "{french}");
    let english = screen_in(Locale::En, "support-loaded");
    assert!(english.contains("\"status\":\"In progress\""), "{english}");
    assert!(!english.contains("In Progress"), "{english}");

    let french = screen_in(Locale::FrCa, "support-request-loaded");
    assert!(french.contains("\"status_name\":\"En cours\""), "{french}");
    let english = screen_in(Locale::En, "support-request-loaded");
    assert!(
        english.contains("\"status_name\":\"In progress\""),
        "{english}"
    );
}

/// District HQ by voice speaks the core's reviewed French: the residency
/// statement and its per-region line, and the voice dock on another screen.
#[test]
fn hq_voice_is_in_french() {
    let french = screen_in(Locale::FrCa, "hq-voice-disclosure-region");
    assert!(french.contains("Où votre voix est traitée"), "{french}");
    assert!(
        french.contains("Votre voix est traitée aux États-Unis"),
        "{french}"
    );
    assert!(
        french.contains("se trouvent dans la région Canada"),
        "{french}"
    );
    assert!(french.contains("\"Démarrer le mode vocal\""), "{french}");
    let (_, docked) = cases()
        .into_iter()
        .find(|(case, _)| *case == "hq-voice-dock")
        .expect("the dock case");
    let dock =
        with_locale(Locale::FrCa, || shell_view(&docked.model).voice_dock).expect("the dock");
    assert_eq!(dock.title, "Mode vocal District HQ");
    assert_eq!(dock.review_label, "Vérifier dans District HQ");
    assert_eq!(dock.voice.stop_label, "Arrêter le mode vocal");
    assert_eq!(
        dock.voice.line.as_deref(),
        Some("À l'écoute. Parlez à District HQ.")
    );
}

/// The Messenger and Instagram window's badge and warning are the core's
/// reviewed French, as the web Inbox says them.
#[test]
fn the_meta_reply_window_is_in_french() {
    let badge = screen_in(Locale::FrCa, "parity-thread-meta-human-agent");
    assert!(
        badge.contains("\"human_agent\":\"Réponse d'un agent humain (fenêtre de 7 jours)\""),
        "{badge}"
    );
    let closed = screen_in(Locale::FrCa, "parity-thread-meta-closed");
    assert!(
        closed.contains("\"window_closed\":\"Fenêtre de réponse fermée : Messenger et Instagram"),
        "{closed}"
    );
}
