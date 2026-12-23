// AI generated
use std::collections::HashMap;

pub fn get_positions(
    names: &Vec<String>,
    ingredients: &Vec<Vec<(String, i64)>>,
    distance_multiply: f64,
) -> std::result::Result<Vec<(f64, f64)>, String> {
    const MIN_DIST: f64 = 1000.0;
    const ITERATIONS: usize = 400;
    const REPULSION: f64 = 3000000.0; // слабое общее отталкивание
    const GRAVITY: f64 = 0.001; // удерживает несвязные компоненты рядом
    const STEP: f64 = 0.1;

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

    // имя -> индекс (при дубликатах берётся первый)
    let mut index: HashMap<&str, usize> = HashMap::with_capacity(n);
    for (i, name) in names.iter().enumerate() {
        index.entry(name.as_str()).or_insert(i);
    }

    // Суммарный вес связи между парой рецептов (в обе стороны)
    let mut weights: HashMap<(usize, usize), f64> = HashMap::new();
    for (i, ings) in ingredients.iter().enumerate() {
        for (name, amount) in ings {
            let Some(&j) = index.get(name.as_str()) else {
                continue; // ингредиент не найден -> связь игнорируется
            };
            if i == j || *amount <= 0 {
                continue;
            }
            *weights.entry((i.min(j), i.max(j))).or_insert(0.0) += *amount as f64;
        }
    }

    // Целевая длина пружины: больше amount -> ближе, но не меньше MIN_DIST
    let mut edges: Vec<(usize, usize, f64)> = weights
        .into_iter()
        .map(|((a, b), w)| (a, b, MIN_DIST + distance_multiply * 20.0 / w))
        .collect();
    edges.sort_by_key(|&(a, b, _)| (a, b)); // детерминированный порядок

    // Начальные позиции: спираль Фибоначчи (без совпадающих точек)
    let mut pos: Vec<[f64; 2]> = (0..n)
        .map(|i| {
            let r = MIN_DIST * (i as f64).sqrt();
            let a = i as f64 * 2.399_963_229_728_653; // золотой угол
            [r * a.cos(), r * a.sin()]
        })
        .collect();

    let mut disp = vec![[0.0f64; 2]; n];

    for it in 0..ITERATIONS {
        let cooling = 1.0 - it as f64 / ITERATIONS as f64;
        let max_move = MIN_DIST * cooling + 0.05;

        for d in disp.iter_mut() {
            *d = [0.0, 0.0];
        }

        // Отталкивание всех пар
        for i in 0..n {
            for j in (i + 1)..n {
                let dx = pos[i][0] - pos[j][0];
                let dy = pos[i][1] - pos[j][1];
                let d = (dx * dx + dy * dy).sqrt().max(1e-6);
                let f = REPULSION / d;
                let (ux, uy) = (dx / d, dy / d);
                disp[i][0] += ux * f;
                disp[i][1] += uy * f;
                disp[j][0] -= ux * f;
                disp[j][1] -= uy * f;
            }
        }

        // Пружины по рёбрам
        for &(a, b, target) in &edges {
            let dx = pos[a][0] - pos[b][0];
            let dy = pos[a][1] - pos[b][1];
            let d = (dx * dx + dy * dy).sqrt().max(1e-6);
            let f = d - target; // >0 тянем друг к другу, <0 раздвигаем
            let (ux, uy) = (dx / d, dy / d);
            disp[a][0] -= ux * f;
            disp[a][1] -= uy * f;
            disp[b][0] += ux * f;
            disp[b][1] += uy * f;
        }

        // Применяем смещение с ограничением шага
        for i in 0..n {
            let mx = (disp[i][0] - pos[i][0] * GRAVITY) * STEP;
            let my = (disp[i][1] - pos[i][1] * GRAVITY) * STEP;
            let len = (mx * mx + my * my).sqrt();
            let k = if len > max_move { max_move / len } else { 1.0 };
            pos[i][0] += mx * k;
            pos[i][1] += my * k;
        }
    }

    // Жёсткая гарантия минимальной дистанции
    for _ in 0..500 {
        let mut moved = false;
        for i in 0..n {
            for j in (i + 1)..n {
                let dx = pos[i][0] - pos[j][0];
                let dy = pos[i][1] - pos[j][1];
                let d = (dx * dx + dy * dy).sqrt();
                if d < MIN_DIST - 1e-9 {
                    let (ux, uy) = if d > 1e-9 {
                        (dx / d, dy / d)
                    } else {
                        let a = (i + j) as f64;
                        (a.cos(), a.sin())
                    };
                    let push = (MIN_DIST - d) * 0.5 + 1e-6;
                    pos[i][0] += ux * push;
                    pos[i][1] += uy * push;
                    pos[j][0] -= ux * push;
                    pos[j][1] -= uy * push;
                    moved = true;
                }
            }
        }
        if !moved {
            break;
        }
    }

    // Центрируем в (0, 0)
    let cx = pos.iter().map(|p| p[0]).sum::<f64>() / n as f64;
    let cy = pos.iter().map(|p| p[1]).sum::<f64>() / n as f64;

    Ok(pos.into_iter().map(|p| (p[0] - cx, p[1] - cy)).collect())
}
