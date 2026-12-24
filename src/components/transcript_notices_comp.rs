//! Translated from pi-web components/TranscriptNotices.tsx, function by
//! function: `TRANSCRIPT_NOTICE_WARNING_COLOR`, `costSuffix`,
//! `transcriptNoticeText`, `cacheMissSummaryText`, `TranscriptNoticeLines`.
//!
//! TODO(untranslated): `TranscriptNoticeLines`' React body (`memo`, the `<div>`
//! tree, the warning `<svg>` path) — the lines it draws and their order, tone
//! and geometry are below; the elements need a renderer.
//!
//! The `TranscriptNotice` union and `CacheMissSummary` come from pi-web
//! `lib/transcript-notices.ts`: `lib/transcript_notices.rs` (another line's
//! file) has `CacheMissSummary` and the formatters but not the notice union,
//! so it is declared here.

use crate::lib::transcript_notices::{
    format_cache_warm_cost, format_notice_cost, format_notice_tokens,
};

pub const MODULE: &str = "components/TranscriptNotices.tsx";
pub const TRANSCRIPT_NOTICES_FONT_SIZE: f32 = 12.0;

/// pi's TUI draws these lines in its warning color, cache warming dim (#1265).
pub const TRANSCRIPT_NOTICE_WARNING_COLOR: &str = "var(--warning)";

/// pi-web `lib/transcript-notices.ts` `TranscriptNotice`.
#[derive(Clone, Debug, PartialEq)]
pub enum TranscriptNotice {
    /// An assistant response re-billed prompt tokens a cache should have served.
    CacheMiss {
        missed_tokens: u64,
        missed_cost: f64,
        idle_minutes: Option<u64>,
        model_changed: bool,
    },
    /// Billed prompt-cache warming outside model context.
    CacheWarm { cost: f64, note: Option<String> },
    /// What a compaction or branch summary billed.
    SummaryCost {
        /// "compaction" | "branch_summary"
        source: &'static str,
        tokens: u64,
        cost: f64,
    },
    /// A provider dropped reasoning from the request.
    ReasoningDropped {
        /// "anthropic" | "openai"
        provider: &'static str,
        count: u64,
        reasons: Option<Vec<String>>,
    },
}

impl TranscriptNotice {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::CacheMiss { .. } => "cache_miss",
            Self::CacheWarm { .. } => "cache_warm",
            Self::SummaryCost { .. } => "summary_cost",
            Self::ReasoningDropped { .. } => "reasoning_dropped",
        }
    }
}

/// `Translate` from lib/i18n/types.ts.
pub type Translate<'a> = &'a dyn Fn(&str, &[(&str, &str)]) -> String;

fn cost_suffix(t: Translate, cost: f64) -> String {
    match format_notice_cost(cost) {
        Some(formatted) => t("transcriptNotice.costSuffix", &[("cost", &formatted)]),
        None => String::new(),
    }
}

/// One notice's line.
pub fn transcript_notice_text(t: Translate, notice: &TranscriptNotice) -> String {
    match notice {
        TranscriptNotice::CacheMiss {
            missed_tokens,
            missed_cost,
            idle_minutes,
            model_changed,
        } => {
            let tokens = format_notice_tokens(*missed_tokens as f64);
            let cost = cost_suffix(t, *missed_cost);
            if *model_changed {
                return t(
                    "transcriptNotice.cacheMissModelSwitch",
                    &[("tokens", &tokens), ("cost", &cost)],
                );
            }
            if let Some(minutes) = idle_minutes {
                return t(
                    "transcriptNotice.cacheMissIdle",
                    &[
                        ("tokens", &tokens),
                        ("cost", &cost),
                        ("minutes", &minutes.to_string()),
                    ],
                );
            }
            t(
                "transcriptNotice.cacheMiss",
                &[("tokens", &tokens), ("cost", &cost)],
            )
        }
        TranscriptNotice::CacheWarm { cost, note } => {
            let note = match note {
                Some(note) => t("transcriptNotice.cacheWarmedNote", &[("note", note)]),
                None => String::new(),
            };
            t(
                "transcriptNotice.cacheWarmed",
                &[("note", &note), ("cost", &format_cache_warm_cost(*cost))],
            )
        }
        TranscriptNotice::SummaryCost {
            source,
            tokens,
            cost,
        } => {
            let key = if *source == "compaction" {
                "transcriptNotice.compactionCost"
            } else {
                "transcriptNotice.branchSummaryCost"
            };
            t(
                key,
                &[
                    ("tokens", &format_notice_tokens(*tokens as f64)),
                    ("cost", &cost_suffix(t, *cost)),
                ],
            )
        }
        TranscriptNotice::ReasoningDropped {
            provider,
            count,
            reasons,
        } => {
            let noun = if *provider == "openai" {
                "reasoningItemsDropped"
            } else {
                "thinkingDropped"
            };
            let one = if *count == 1 { "One" } else { "" };
            let reasons = match reasons {
                Some(reasons) if !reasons.is_empty() => t(
                    "transcriptNotice.droppedReasons",
                    &[("reasons", &reasons.join(", "))],
                ),
                _ => String::new(),
            };
            t(
                &format!("transcriptNotice.{noun}{one}"),
                &[("count", &count.to_string()), ("reasons", &reasons)],
            )
        }
    }
}

/// The folded Process details header's part for the cache misses inside it.
pub fn cache_miss_summary_text(
    t: Translate,
    count: usize,
    missed_tokens: u64,
    missed_cost: f64,
) -> String {
    let params = [
        ("count", count.to_string()),
        ("tokens", format_notice_tokens(missed_tokens as f64)),
        ("cost", cost_suffix(t, missed_cost)),
    ];
    let params: Vec<(&str, &str)> = params
        .iter()
        .map(|(key, value)| (*key, value.as_str()))
        .collect();
    t(
        if count == 1 {
            "transcriptNotice.foldCacheMiss"
        } else {
            "transcriptNotice.foldCacheMisses"
        },
        &params,
    )
}

/// One line per notice: its text and whether it is drawn in the warning color.
#[derive(Clone, Debug, PartialEq)]
pub struct TranscriptNoticeLine {
    pub text: String,
    pub warning: bool,
}

/// `TranscriptNoticeLines`: a compaction's cost is drawn in its card, so it is
/// left out here; nothing left draws nothing.
pub fn transcript_notice_lines(
    t: Translate,
    notices: &[TranscriptNotice],
) -> Vec<TranscriptNoticeLine> {
    notices
        .iter()
        .filter(|notice| {
            !matches!(notice, TranscriptNotice::SummaryCost { source, .. } if *source == "compaction")
        })
        .map(|notice| TranscriptNoticeLine {
            text: transcript_notice_text(t, notice),
            // Only cache warming is dim; every other kind warns.
            warning: notice.kind() != "cache_warm",
        })
        .collect()
}

/// The line's geometry: `13px` warning icon at `marginTop: 3`, a `6px` gap,
/// 12px text over 1.5, and the block's `-6px 0 12px` margin with a 2px gap.
pub const TRANSCRIPT_NOTICE_ICON_SIZE: f32 = 13.0;
pub const TRANSCRIPT_NOTICE_ICON_MARGIN_TOP: f32 = 3.0;
pub const TRANSCRIPT_NOTICE_GAP: f32 = 6.0;
pub const TRANSCRIPT_NOTICE_LINE_HEIGHT: f32 = 1.5;
pub const TRANSCRIPT_NOTICE_LINES_GAP: f32 = 2.0;
pub const TRANSCRIPT_NOTICE_MARGIN: (f32, f32) = (-6.0, 12.0);
/// The warning triangle's outline (`M10.3 3.9 1.8 18…`) and its two lines.
pub const TRANSCRIPT_NOTICE_WARNING_PATH: &str =
    "M10.3 3.9 1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0z";
pub const TRANSCRIPT_NOTICE_WARNING_LINES: [(f32, f32, f32, f32); 2] =
    [(12.0, 9.0, 12.0, 13.0), (12.0, 17.0, 12.01, 17.0)];

#[cfg(test)]
mod tests {
    use super::*;

    fn en(key: &str, params: &[(&str, &str)]) -> String {
        let message = crate::lib::lib_i18n_messages_en::message(key).unwrap_or(key);
        crate::lib::lib_i18n_format::interpolate_message(message, params)
    }

    fn t() -> Translate<'static> {
        &|key, params| en(key, params)
    }

    fn cache_miss(tokens: u64, cost: f64) -> TranscriptNotice {
        TranscriptNotice::CacheMiss {
            missed_tokens: tokens,
            missed_cost: cost,
            idle_minutes: None,
            model_changed: false,
        }
    }

    #[test]
    fn module_and_geometry_match_source() {
        assert_eq!(TRANSCRIPT_NOTICE_WARNING_COLOR, "var(--warning)");
        assert_eq!(TRANSCRIPT_NOTICES_FONT_SIZE, 12.0);
        assert_eq!(TRANSCRIPT_NOTICE_ICON_SIZE, 13.0);
        assert_eq!(TRANSCRIPT_NOTICE_ICON_MARGIN_TOP, 3.0);
        assert_eq!(TRANSCRIPT_NOTICE_GAP, 6.0);
        assert_eq!(TRANSCRIPT_NOTICE_LINE_HEIGHT, 1.5);
        assert_eq!(TRANSCRIPT_NOTICE_LINES_GAP, 2.0);
        assert_eq!(TRANSCRIPT_NOTICE_MARGIN, (-6.0, 12.0));
    }

    #[test]
    fn a_cache_miss_reads_its_cost_from_a_cent_up() {
        assert_eq!(
            transcript_notice_text(t(), &cache_miss(8_500, 0.0)),
            "Cache miss: 8.5k tokens re-billed"
        );
        assert_eq!(
            transcript_notice_text(t(), &cache_miss(8_500, 0.05)),
            "Cache miss: 8.5k tokens re-billed (~$0.05)"
        );
        // Under a cent the suffix is empty, not "$0.00".
        assert_eq!(
            transcript_notice_text(t(), &cache_miss(1_200, 0.001)),
            "Cache miss: 1.2k tokens re-billed"
        );
    }

    #[test]
    fn the_model_switch_wins_over_idle() {
        let notice = TranscriptNotice::CacheMiss {
            missed_tokens: 1_200,
            missed_cost: 0.05,
            idle_minutes: Some(30),
            model_changed: true,
        };
        assert_eq!(
            transcript_notice_text(t(), &notice),
            "Cache miss after model switch: 1.2k tokens re-billed (~$0.05)"
        );
        let notice = TranscriptNotice::CacheMiss {
            missed_tokens: 1_200,
            missed_cost: 0.05,
            idle_minutes: Some(30),
            model_changed: false,
        };
        assert_eq!(
            transcript_notice_text(t(), &notice),
            "Cache miss after 30m idle: 1.2k tokens re-billed (~$0.05)"
        );
    }

    #[test]
    fn cache_warming_matches_source() {
        assert_eq!(
            transcript_notice_text(
                t(),
                &TranscriptNotice::CacheWarm {
                    cost: 0.0012,
                    note: None
                }
            ),
            "Cache warmed: $0.0012"
        );
        assert_eq!(
            transcript_notice_text(
                t(),
                &TranscriptNotice::CacheWarm {
                    cost: 0.01,
                    note: Some("retry".into())
                }
            ),
            "Cache warmed (retry): $0.010"
        );
    }

    #[test]
    fn summary_costs_name_their_source() {
        let compaction = TranscriptNotice::SummaryCost {
            source: "compaction",
            tokens: 8_500,
            cost: 0.25,
        };
        assert_eq!(
            transcript_notice_text(t(), &compaction),
            "Compaction: 8.5k tokens billed (~$0.25)"
        );
        let branch = TranscriptNotice::SummaryCost {
            source: "branch_summary",
            tokens: 8_500,
            cost: 0.25,
        };
        assert_eq!(
            transcript_notice_text(t(), &branch),
            "Branch summary: 8.5k tokens billed (~$0.25)"
        );
    }

    #[test]
    fn reasoning_drops_pick_the_noun_by_provider_and_count() {
        let one = TranscriptNotice::ReasoningDropped {
            provider: "anthropic",
            count: 1,
            reasons: None,
        };
        assert_eq!(
            transcript_notice_text(t(), &one),
            "Anthropic dropped 1 thinking block (details in session)"
        );
        let many = TranscriptNotice::ReasoningDropped {
            provider: "anthropic",
            count: 3,
            reasons: Some(vec!["redacted".into(), "signature".into()]),
        };
        assert_eq!(
            transcript_notice_text(t(), &many),
            "Anthropic dropped 3 thinking blocks: redacted, signature (details in session)"
        );
        let openai = TranscriptNotice::ReasoningDropped {
            provider: "openai",
            count: 1,
            reasons: Some(Vec::new()),
        };
        assert_eq!(
            transcript_notice_text(t(), &openai),
            "OpenAI dropped 1 reasoning item (details in session)"
        );
    }

    #[test]
    fn the_fold_header_counts_and_sums() {
        assert_eq!(
            cache_miss_summary_text(t(), 1, 1_200, 0.05),
            "cache miss 1.2k tokens (~$0.05)"
        );
        assert_eq!(
            cache_miss_summary_text(t(), 3, 8_500, 0.0),
            "3 cache misses 8.5k tokens"
        );
    }

    #[test]
    fn a_compactions_cost_line_is_left_to_its_card() {
        let lines = transcript_notice_lines(
            t(),
            &[
                TranscriptNotice::SummaryCost {
                    source: "compaction",
                    tokens: 8_500,
                    cost: 0.25,
                },
                cache_miss(1_200, 0.0),
            ],
        );
        assert_eq!(lines.len(), 1);
        assert!(lines[0].warning);
        assert_eq!(lines[0].text, "Cache miss: 1.2k tokens re-billed");
        assert!(transcript_notice_lines(
            t(),
            &[TranscriptNotice::SummaryCost {
                source: "compaction",
                tokens: 1,
                cost: 0.0
            }]
        )
        .is_empty());
    }

    #[test]
    fn only_cache_warming_is_dim() {
        let lines = transcript_notice_lines(
            t(),
            &[
                TranscriptNotice::CacheWarm {
                    cost: 0.01,
                    note: None,
                },
                TranscriptNotice::SummaryCost {
                    source: "branch_summary",
                    tokens: 1,
                    cost: 0.0,
                },
            ],
        );
        assert!(!lines[0].warning);
        assert!(lines[1].warning);
    }
}
