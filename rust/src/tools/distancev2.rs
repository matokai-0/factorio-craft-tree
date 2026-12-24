// ai generated
use std::collections::{HashMap, VecDeque};

pub fn get_positions(
    names: &Vec<String>,
    ingredients: &Vec<Vec<(String, i64)>>,
    distance_multiply: f64,
) -> std::result::Result<Vec<(f64, f64)>, String> {
    const MIN_DIST: f64 = 200.0;
    const LAYER_GAP_FACTOR: f64 = 1.5; // Vertical step relative to horizontal.
    const ORDER_SWEEPS: usize = 24; // Passes to reduce crossings
    const REFINE_ITERS: usize = 40; // X-alignment passes
    const Y_AXIS_UP: bool = true; // true: raw materials at the top with Y-axis up (Bevy), false: screen coordinates

    if !distance_multiply.is_finite() || distance_multiply <= 0.0 {
        return Err(format!("invalid distance_multiply: {distance_multiply}"));
    }
    if names.len() != ingredients.len() {
        return Err("names and ingredients have different lengths".to_string());
    }
    let n = names.len();
    if n == 0 {
        return Ok(vec![]);
    }

    // Gap is at least MIN_DIST, so a factor < 1 won't compress below the minimum.
    let x_gap = MIN_DIST * distance_multiply.max(1.0);
    let y_gap = x_gap * LAYER_GAP_FACTOR;

    let mut index: HashMap<&str, usize> = HashMap::with_capacity(n);
    for (i, name) in names.iter().enumerate() {
        index.entry(name.as_str()).or_insert(i);
    }

    // Directed edges (product i <- ingredient j) with summed amount.
    let mut w: HashMap<(usize, usize), f64> = HashMap::new();
    for (i, ings) in ingredients.iter().enumerate() {
        for (name, amount) in ings {
            let Some(&j) = index.get(name.as_str()) else {
                continue; // ingredient not found -> ignore relation
            };
            if i == j || *amount <= 0 {
                continue;
            }
            *w.entry((i, j)).or_insert(0.0) += *amount as f64;
        }
    }
    let mut edges: Vec<((usize, usize), f64)> = w.into_iter().collect();
    edges.sort_by_key(|&(k, _)| k); // determinism

    // deps[i] = ingredients of i (above), users[j] = where j is used (below).
    let mut deps: Vec<Vec<(usize, f64)>> = vec![vec![]; n];
    let mut users: Vec<Vec<(usize, f64)>> = vec![vec![]; n];
    for &((i, j), wt) in &edges {
        deps[i].push((j, wt));
        users[j].push((i, wt));
    }

    // 1. Layers: longest-path via Kahn's algorithm, cycles are broken forcefully.
    let mut indeg: Vec<usize> = deps.iter().map(|d| d.len()).collect();
    let mut done = vec![false; n];
    let mut layer = vec![0usize; n];
    let mut queue: VecDeque<usize> = (0..n).filter(|&i| indeg[i] == 0).collect();
    for _ in 0..n {
        let i = match queue.pop_front() {
            Some(i) => i,
            None => (0..n)
                .filter(|&k| !done[k])
                .min_by_key(|&k| (indeg[k], k))
                .unwrap(),
        };
        layer[i] = deps[i]
            .iter()
            .filter(|(j, _)| done[*j])
            .map(|(j, _)| layer[*j] + 1)
            .max()
            .unwrap_or(0);
        done[i] = true;
        for &(u, _) in &users[i] {
            if !done[u] {
                indeg[u] -= 1;
                if indeg[u] == 0 {
                    queue.push_back(u);
                }
            }
        }
    }

    let layer_count = layer.iter().copied().max().unwrap_or(0) + 1;
    let mut layers: Vec<Vec<usize>> = vec![vec![]; layer_count];
    for i in 0..n {
        layers[layer[i]].push(i);
    }

    // Initial order: more frequently used items on the left.
    let mut x = vec![0.0f64; n];
    for l in layers.iter_mut() {
        l.sort_by(|&a, &b| users[b].len().cmp(&users[a].len()).then(a.cmp(&b)));
        assign_centered(l, &mut x, x_gap);
    }

    // 2. Intra-layer ordering (barycenter).
    for sweep in 0..ORDER_SWEEPS {
        if sweep % 2 == 0 {
            for l in 1..layer_count {
                reorder(&mut layers[l], &deps, &mut x, x_gap);
            }
        } else {
            for l in (0..layer_count.saturating_sub(1)).rev() {
                reorder(&mut layers[l], &users, &mut x, x_gap);
            }
        }
    }

    // 3. X-alignment: attraction to neighbors weighted by amount + minimum gap.
    for _ in 0..REFINE_ITERS {
        for l in (0..layer_count).chain((0..layer_count).rev()) {
            let desired: Vec<f64> = layers[l]
                .iter()
                .map(|&v| {
                    let (mut sum, mut wsum) = (0.0, 0.0);
                    for &(u, wt) in deps[v].iter().chain(users[v].iter()) {
                        sum += x[u] * wt;
                        wsum += wt;
                    }
                    if wsum > 0.0 { sum / wsum } else { x[v] }
                })
                .collect();
            let placed = place_with_gap(&desired, x_gap);
            for (k, &v) in layers[l].iter().enumerate() {
                x[v] = placed[k];
            }
        }
    }

    // Center along X.
    let cx = x.iter().sum::<f64>() / n as f64;
    let sign = if Y_AXIS_UP { -1.0 } else { 1.0 };
    Ok((0..n)
        .map(|i| (x[i] - cx, sign * layer[i] as f64 * y_gap))
        .collect())
}

/// Lays out layer nodes in order, centered around 0.
fn assign_centered(order: &[usize], x: &mut [f64], gap: f64) {
    let mid = (order.len() as f64 - 1.0) / 2.0;
    for (k, &v) in order.iter().enumerate() {
        x[v] = (k as f64 - mid) * gap;
    }
}

/// Sort layer by weighted average X of neighbors (unpositioned neighbors are ignored).
fn reorder(order: &mut Vec<usize>, nbrs: &[Vec<(usize, f64)>], x: &mut [f64], gap: f64) {
    let key = |v: usize| -> f64 {
        let (mut sum, mut wsum) = (0.0, 0.0);
        for &(u, wt) in &nbrs[v] {
            sum += x[u] * wt;
            wsum += wt;
        }
        if wsum > 0.0 { sum / wsum } else { x[v] }
    };
    let mut keyed: Vec<(f64, usize)> = order.iter().map(|&v| (key(v), v)).collect();
    keyed.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap().then(a.1.cmp(&b.1)));
    *order = keyed.into_iter().map(|(_, v)| v).collect();
    assign_centered(order, x, gap);
}

/// Closest positions to desired (least squares) preserving order and gap >= gap (PAVA).
fn place_with_gap(desired: &[f64], gap: f64) -> Vec<f64> {
    let mut blocks: Vec<(f64, usize)> = Vec::with_capacity(desired.len()); // (sum, amount)
    for (k, d) in desired.iter().enumerate() {
        blocks.push((d - k as f64 * gap, 1));
        while blocks.len() >= 2 {
            let (s2, c2) = blocks[blocks.len() - 1];
            let (s1, c1) = blocks[blocks.len() - 2];
            if s1 / c1 as f64 > s2 / c2 as f64 {
                blocks.pop();
                *blocks.last_mut().unwrap() = (s1 + s2, c1 + c2);
            } else {
                break;
            }
        }
    }
    let mut out = Vec::with_capacity(desired.len());
    for (s, c) in blocks {
        let mean = s / c as f64;
        for _ in 0..c {
            out.push(mean + out.len() as f64 * gap);
        }
    }
    out
}
