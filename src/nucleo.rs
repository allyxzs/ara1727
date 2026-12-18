//! Volleyball rotation lab core (pure, testable, offline, no crates).

#[derive(Debug, Clone)]
pub struct Input {
    pub rotation: u32,
    pub system: String,
    pub formation: String,
    pub attack_focus: String,
    pub libero: bool,
}

#[derive(Debug, Clone)]
pub struct Position {
    pub zone: u32,
    pub role: String,
    pub row: String,
    pub x: u32,
    pub y: u32,
}

#[derive(Debug, Clone)]
pub struct Report {
    pub rotation: u32,
    pub system: String,
    pub setter_zone: u32,
    pub front_attackers: u32,
    pub receive_score: u32,
    pub block_score: u32,
    pub tempo_score: u32,
    pub positions: Vec<Position>,
    pub recommendation: String,
}

pub fn demo_input() -> Input {
    Input { rotation: 4, system: "5-1".into(), formation: "w".into(),
            attack_focus: "left".into(), libero: true }
}

fn get_str(text: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let start = text.find(&pat)? + pat.len();
    let rest = text[start..].trim_start().strip_prefix(':')?.trim_start();
    if let Some(stripped) = rest.strip_prefix('"') {
        let end = stripped.find('"')?;
        Some(stripped[..end].to_string())
    } else {
        let end = rest.find(|c: char| c == ',' || c == '}').unwrap_or(rest.len());
        Some(rest[..end].trim().to_string())
    }
}

pub fn parse_input(text: &str) -> Result<Input, String> {
    let rotation: u32 = get_str(text, "rotation")
        .ok_or("rotation is required")?
        .parse()
        .map_err(|_| "rotation must be a number 1-6".to_string())?;
    Ok(Input {
        rotation,
        system: get_str(text, "system").ok_or("system is required")?,
        formation: get_str(text, "formation").ok_or("formation is required")?,
        attack_focus: get_str(text, "attackFocus").ok_or("attackFocus is required")?,
        libero: get_str(text, "libero").map(|v| v == "yes" || v == "true").unwrap_or(false),
    })
}

const ROLES: [&str; 6] = ["Setter", "Outside 1", "Middle 1", "Opposite", "Outside 2", "Middle 2"];
// Court coordinates per zone (x: left->right, y: net->baseline), zones 1..=6.
const ZONE_XY: [(u32, u32); 6] = [(82, 84), (82, 20), (50, 16), (18, 20), (18, 84), (50, 72)];

pub fn analyze(input: &Input) -> Result<Report, String> {
    if !(1..=6).contains(&input.rotation) {
        return Err("rotation must be between 1 and 6".into());
    }
    if !["5-1", "6-2", "4-2"].contains(&input.system.as_str()) {
        return Err("system must be 5-1, 6-2 or 4-2".into());
    }
    if !["w", "u", "stack"].contains(&input.formation.as_str()) {
        return Err("formation must be w, u or stack".into());
    }
    if !["left", "middle", "right", "backRow"].contains(&input.attack_focus.as_str()) {
        return Err("attackFocus must be left, middle, right or backRow".into());
    }
    let shift = (input.rotation - 1) as usize;
    let mut positions = Vec::new();
    let mut setter_zone = 0;
    let mut front_attackers: u32 = 0;
    for (i, role) in ROLES.iter().enumerate() {
        let zone = ((i + shift) % 6) as u32 + 1;
        let front = (2..=4).contains(&zone);
        if *role == "Setter" {
            setter_zone = zone;
        } else if front {
            front_attackers += 1;
        }
        let (x, y) = ZONE_XY[(zone - 1) as usize];
        positions.push(Position {
            zone,
            role: role.to_string(),
            row: if front { "front".into() } else { "back".into() },
            x,
            y,
        });
    }
    positions.sort_by_key(|p| p.zone);
    if input.system == "6-2" {
        front_attackers = (front_attackers + 1).min(3); // back-row setter frees a front attacker
    }
    if input.system == "4-2" {
        front_attackers = front_attackers.saturating_sub(1).max(1);
    }
    let formation_base: i32 = match input.formation.as_str() {
        "w" => 72,
        "u" => 68,
        _ => 63,
    };
    let receive_score = (formation_base + if input.libero { 12 } else { 0 }
        + if (5..=6).contains(&setter_zone) { 4 } else { 0 })
    .clamp(5, 98) as u32;
    let middle_front = positions.iter().any(|p| p.role.starts_with("Middle") && p.row == "front");
    let block_base: i32 = match input.attack_focus.as_str() {
        "middle" => if middle_front { 84 } else { 52 },
        "left" | "right" => 70,
        _ => 62,
    };
    let block_score = (block_base + if front_attackers >= 3 { 6 } else { 0 }).clamp(5, 98) as u32;
    let tempo_score = (46 + front_attackers * 14
        + if input.system == "5-1" { 10 } else { 0 }) as u32;
    let recommendation = if setter_zone == 1 {
        "Setter in zone 1: stack the receive and let the setter penetrate early.".to_string()
    } else if front_attackers >= 3 {
        "Three front attackers: run tempo through the middle to hold their block.".to_string()
    } else if !middle_front {
        "No middle in the front row: protect the middle with the pin blockers pinching in.".to_string()
    } else {
        "Balanced rotation: serve tough and set the quick on a good pass.".to_string()
    };
    Ok(Report {
        rotation: input.rotation,
        system: input.system.clone(),
        setter_zone,
        front_attackers,
        receive_score,
        block_score,
        tempo_score,
        positions,
        recommendation,
    })
}

impl Report {
    pub fn to_json(&self) -> String {
        let pos: Vec<String> = self.positions.iter().map(|p| {
            format!("{{\"zone\":{},\"role\":\"{}\",\"row\":\"{}\",\"x\":{},\"y\":{}}}",
                    p.zone, p.role, p.row, p.x, p.y)
        }).collect();
        format!(
            "{{\"receiveScore\":{},\"rotation\":{},\"system\":\"{}\",\"setterZone\":{},\"frontAttackers\":{},\"blockScore\":{},\"tempoScore\":{},\"positions\":[{}],\"recommendation\":\"{}\"}}",
            self.receive_score, self.rotation, self.system, self.setter_zone,
            self.front_attackers, self.block_score, self.tempo_score,
            pos.join(","), self.recommendation)
    }
}

pub fn chart_bars() -> Vec<(String, f64)> {
    let r = analyze(&demo_input()).expect("demo input is valid");
    vec![
        ("Receive".into(), r.receive_score as f64),
        ("Block".into(), r.block_score as f64),
        ("Tempo".into(), r.tempo_score as f64),
        ("Front attackers x25".into(), r.front_attackers as f64 * 25.0),
        ("Rotation x10".into(), r.rotation as f64 * 10.0),
    ]
}
