//! Pair and setting resolution.

use std::cmp::Ordering;

use super::types::{
    Choice, Order, PairVotes, PolicyError, Reason, SettingInput, SettingResolution, VariantCost,
    VariantId, Verification,
};

/// What the votes of one pair add up to.
#[derive(Debug, Clone, PartialEq, Eq)]
enum PairOutcome {
    Preferred(VariantId),
    Tie,
    Unresolved(Reason),
}

/// Resolves one setting from the votes of its pairs and, optionally, timing summaries.
///
/// Unresolved settings are a normal result: the returned [`SettingResolution`] has no candidate and
/// says why. Errors are reserved for inconsistent input.
///
/// # Errors
///
/// Returns a [`PolicyError`] when a pair has identical variants, a vote names a variant outside
/// its pair, pairs of one setting use different variants, or a timing is not a positive number.
pub fn resolve_setting(input: &SettingInput) -> Result<SettingResolution, PolicyError> {
    let Some(first_pair) = input.pairs.first() else {
        return Ok(finish(input, None, Reason::InsufficientVotes));
    };

    for pair in &input.pairs {
        if !pair.variants.same_set(&first_pair.variants) {
            return Err(PolicyError::MismatchedVariants {
                pair_id: pair.pair_id.clone(),
            });
        }
    }

    let outcomes = input
        .pairs
        .iter()
        .map(evaluate_pair)
        .collect::<Result<Vec<_>, _>>()?;

    if let Some(reason) = outcomes
        .iter()
        .filter_map(|outcome| match outcome {
            PairOutcome::Unresolved(reason) => Some(*reason),
            _ => None,
        })
        .min()
    {
        return Ok(finish(input, None, reason));
    }

    let mut preferred: Vec<&VariantId> = Vec::new();
    for outcome in &outcomes {
        if let PairOutcome::Preferred(variant) = outcome
            && !preferred.contains(&variant)
        {
            preferred.push(variant);
        }
    }

    match preferred.as_slice() {
        [] => resolve_tie(input),
        [variant] => {
            let all_pairs_prefer = outcomes
                .iter()
                .all(|outcome| matches!(outcome, PairOutcome::Preferred(_)));
            let reason = if all_pairs_prefer {
                Reason::Preference
            } else {
                Reason::PreferenceOneScene
            };
            Ok(finish(input, Some((*variant).clone()), reason))
        }
        _ => Ok(finish(input, None, Reason::SceneConflict)),
    }
}

fn finish(input: &SettingInput, candidate: Option<VariantId>, reason: Reason) -> SettingResolution {
    SettingResolution {
        setting: input.setting.clone(),
        candidate,
        reason,
        scope: input.costs.as_ref().map(|costs| costs.scope),
        verification: Verification::Unverified,
    }
}

fn evaluate_pair(pair: &PairVotes) -> Result<PairOutcome, PolicyError> {
    if pair.variants.first == pair.variants.second {
        return Err(PolicyError::IdenticalVariants {
            pair_id: pair.pair_id.clone(),
        });
    }

    for vote in &pair.votes {
        if let Choice::Variant(variant) = &vote.choice
            && !pair.variants.contains(variant)
        {
            return Err(PolicyError::UnknownVariant {
                pair_id: pair.pair_id.clone(),
                variant: variant.clone(),
            });
        }
    }

    let has_straight = pair.votes.iter().any(|vote| vote.order == Order::Straight);
    let has_swapped = pair.votes.iter().any(|vote| vote.order == Order::Swapped);
    if pair.votes.len() < 2 || !has_straight || !has_swapped {
        return Ok(PairOutcome::Unresolved(Reason::InsufficientVotes));
    }

    let mut preferred: Option<&VariantId> = None;
    let mut has_tie = false;
    for vote in &pair.votes {
        match &vote.choice {
            Choice::Tie => has_tie = true,
            Choice::Variant(variant) => match preferred {
                None => preferred = Some(variant),
                Some(existing) if existing != variant => {
                    return Ok(PairOutcome::Unresolved(Reason::Conflict));
                }
                Some(_) => {}
            },
        }
    }

    Ok(match (preferred, has_tie) {
        (Some(_), true) => PairOutcome::Unresolved(Reason::Inconsistent),
        (Some(variant), false) => PairOutcome::Preferred(variant.clone()),
        (None, _) => PairOutcome::Tie,
    })
}

fn valid_cost(variant: &VariantId, cost: &VariantCost) -> Result<(), PolicyError> {
    let valid = |value: f64| value.is_finite() && value > 0.0;
    if valid(cost.median_ms) && valid(cost.p99_ms) {
        Ok(())
    } else {
        Err(PolicyError::InvalidCost {
            variant: variant.clone(),
        })
    }
}

/// Every pair tied: choose the cheaper variant, but only if its p99 is no worse.
fn resolve_tie(input: &SettingInput) -> Result<SettingResolution, PolicyError> {
    let Some(variants) = input.pairs.first().map(|pair| &pair.variants) else {
        return Ok(finish(input, None, Reason::InsufficientVotes));
    };
    let Some(costs) = &input.costs else {
        return Ok(finish(input, None, Reason::NoTiming));
    };
    let (Some(first), Some(second)) = (
        costs.variants.get(&variants.first),
        costs.variants.get(&variants.second),
    ) else {
        return Ok(finish(input, None, Reason::NoTiming));
    };
    valid_cost(&variants.first, first)?;
    valid_cost(&variants.second, second)?;

    let (cheaper_id, cheaper, other) = match first.median_ms.total_cmp(&second.median_ms) {
        Ordering::Less => (&variants.first, first, second),
        Ordering::Greater => (&variants.second, second, first),
        Ordering::Equal => return Ok(finish(input, None, Reason::NoCostDifference)),
    };

    if cheaper.p99_ms <= other.p99_ms {
        Ok(finish(
            input,
            Some(cheaper_id.clone()),
            Reason::TieLowerCost,
        ))
    } else {
        Ok(finish(input, None, Reason::MixedTradeoff))
    }
}
