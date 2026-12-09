//! Resolve random slots in the same seed domain as the R4.

use super::{python_random::PythonRandom, quota_seed::sha256};

pub(super) fn resolve(seed: u32, teams: &[i8], requested: u8) -> Result<Vec<u8>, String> {
    if !(2..=20).contains(&requested) || teams.iter().any(|&team| !(-1..=20).contains(&team)) {
        return Err(
            "Équipes : choisissez —, ? ou un numéro de 1 à 20, avec 2 à 20 équipes demandées."
                .into(),
        );
    }
    let mut random_slots: Vec<_> = (0..teams.len()).filter(|&i| teams[i] == -1).collect();
    let mut resolved: Vec<_> = teams.iter().map(|&team| team.max(0) as u8).collect();
    if random_slots.is_empty() {
        return Ok(resolved);
    }
    let mut population = [0; 21];
    for &team in &resolved {
        population[usize::from(team)] += 1;
    }
    let mut labels: Vec<_> = (1..=20).filter(|&team| population[team] > 0).collect();
    let new = usize::from(requested)
        .saturating_sub(labels.len())
        .min(random_slots.len());
    labels.extend((1..=20).filter(|&team| population[team] == 0).take(new));

    let mut tuple = teams
        .iter()
        .map(i8::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    if teams.len() == 1 {
        tuple.push(',');
    }
    let material = format!("mapgen-random-teams-v1:{seed}:({tuple}):{requested}");
    let mut words = sha256(material.into_bytes());
    // CPython consumes the integer seed as least-significant words first.
    words.reverse();
    let mut rng = PythonRandom::from_words(&words);
    rng.shuffle(&mut random_slots);
    for slot in random_slots {
        let minimum = labels.iter().map(|&team| population[team]).min().unwrap();
        let tied: Vec<_> = labels
            .iter()
            .copied()
            .filter(|&team| population[team] == minimum)
            .collect();
        let team = tied[rng.below(tied.len() as u32) as usize];
        resolved[slot] = team as u8;
        population[team] += 1;
    }
    Ok(resolved)
}

#[cfg(test)]
mod tests {
    use super::resolve;

    #[test]
    fn resolves_r4_random_teams_and_preserves_fixed_slots() {
        assert_eq!(resolve(42, &[-1; 8], 2).unwrap(), [1, 1, 2, 2, 1, 2, 2, 1]);
        assert_eq!(
            resolve(1234, &[-1, 4, 0, -1, 4, -1, 7, -1], 3).unwrap(),
            [1, 4, 0, 1, 4, 7, 7, 7]
        );
        assert_eq!(
            resolve(2026100817, &[3, -1, 0, -1, 2, 3, 1, -1], 2).unwrap(),
            [3, 2, 0, 2, 2, 3, 1, 1]
        );
        assert_eq!(resolve(u32::MAX, &[-1, 0], 20).unwrap(), [1, 0]);
        assert_eq!(
            resolve(
                u32::MAX,
                &[-1, 20, -1, 20, -1, 20, -1, 20, -1, 20, -1, 20, -1, 20, -1, 20, -1, 20, -1, 20],
                20
            )
            .unwrap(),
            [5, 20, 7, 20, 9, 20, 4, 20, 3, 20, 2, 20, 8, 20, 6, 20, 1, 20, 10, 20]
        );
        assert_eq!(resolve(42, &[20, 0, 3, 3], 2).unwrap(), [20, 0, 3, 3]);
        assert!(resolve(42, &[21, -1], 2).is_err());
    }
}
