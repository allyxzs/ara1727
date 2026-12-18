use crate::nucleo::{analyze, demo_input, parse_input};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORTA: u16 = 17270;
pub const PAGINA: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ara1727 · Volleyball Rotation Lab</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;background:radial-gradient(900px 500px at 85% -10%,#f8717133,transparent),linear-gradient(160deg,#070b14,#0d1424 55%,#0a0f1c);color:#e8eefc;min-height:100vh}
.wrap{max-width:1120px;margin:0 auto;padding:28px 18px 40px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:flex-start;justify-content:space-between}
h1{font-size:clamp(28px,5vw,46px);margin:0;line-height:1.05}h1 .num{color:#f87171}
.sub{color:#a9b8d8;font-size:17px;margin:8px 0 0;max-width:640px}
.langs{display:flex;gap:6px;background:#ffffff14;border:1px solid #ffffff22;border-radius:999px;padding:5px}
.langs button{border:0;background:transparent;color:#c7d3ee;padding:7px 14px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#f87171;color:#10131c}
.chips{display:flex;flex-wrap:wrap;gap:8px;margin:18px 0}.chip{border:1px solid #f8717166;color:#f87171;border-radius:999px;padding:5px 12px;font-size:13px;font-weight:650;background:#ffffff0a}
.grid{display:grid;grid-template-columns:minmax(0,1.15fr) minmax(0,1fr);gap:18px}@media(max-width:820px){.grid{grid-template-columns:minmax(0,1fr)}}
.card{background:linear-gradient(165deg,#ffffff14,#ffffff08);border:1px solid #ffffff1f;border-radius:22px;padding:20px;backdrop-filter:blur(10px);box-shadow:0 18px 44px #0008;min-width:0}
.card h2{margin:0 0 14px;font-size:15px;letter-spacing:.14em;text-transform:uppercase;color:#9fb2d8}
.hero-cap{color:#f87171;font-weight:700;margin:12px 2px 0}
.court{position:relative;height:230px;border-radius:18px;overflow:hidden;border:1px solid #ffffff2a}
.court.sand{background:linear-gradient(90deg,#3a2a16,#6b4a1e 48%,#2a1e10 52%,#5c3f1c),repeating-linear-gradient(0deg,#ffffff10 0 2px,transparent 2px 26px);background-blend-mode:overlay}
.court .net{position:absolute;left:50%;top:0;bottom:0;width:8px;transform:translateX(-50%);background:repeating-linear-gradient(0deg,#f87171 0 3px,#ffffff55 3px 9px)}
.dot{position:absolute;width:22px;height:22px;border-radius:50%;background:#f87171;box-shadow:0 0 0 5px #ffffff22,0 6px 16px #000a}
.dot.big{width:30px;height:30px}.d1{left:22%;top:30%}.d2{left:34%;top:64%}.d3{right:34%;top:34%}.d4{right:20%;top:62%}
.wind{position:absolute;top:14px;left:16px;color:#fff;font-weight:800;letter-spacing:.3em;text-shadow:0 2px 8px #000}
.sun{position:absolute;top:10px;right:16px;font-size:30px;color:#f87171}
.court.wheel{background:radial-gradient(circle at 50% 50%,#f8717126,#0c1426 62%)}
.zone{position:absolute;width:52px;height:52px;border-radius:50%;border:2px solid #f87171;background:#101a30;color:#fff;font-size:19px;font-weight:800;cursor:pointer;transform:translate(-50%,-50%)}
.zone:hover,.zone.on{background:#f87171;color:#10131c}
.z1{left:78%;top:72%}.z2{left:78%;top:28%}.z3{left:50%;top:16%}.z4{left:22%;top:28%}.z5{left:22%;top:72%}.z6{left:50%;top:84%}
.hub{position:absolute;left:50%;top:50%;transform:translate(-50%,-50%);font-size:42px;color:#f87171}
.court-svg{width:100%;height:230px;background:linear-gradient(160deg,#3d2a12,#241708);border-radius:18px;border:1px solid #ffffff2a}
.court-svg rect,.court-svg circle,.court-svg path{fill:none;stroke:#f5e7c8;stroke-width:2.5}
.court-svg .rim{stroke:#f87171;stroke-width:4}.court-svg .player{fill:#f87171;stroke:#fff}
.court-svg .playpath{stroke:#f87171;stroke-width:4;stroke-dasharray:9 7;stroke-linecap:round}
.court-svg .screen{stroke:#fff;stroke-width:5;stroke-linecap:round}
.court.heat{display:grid;grid-template-columns:repeat(3,1fr);grid-template-rows:1fr 1fr;gap:8px;padding:10px;background:#0c1426}
.cell{display:flex;align-items:center;justify-content:center;border-radius:14px;font-weight:750;color:#0d1322;text-align:center;padding:8px}
.h1{background:#facc15}.h2{background:#fb923c}.h3{background:#f87171}.h4{background:#38bdf8}.h5{background:#f87171}.h6{background:#facc15}
.fields{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px}
.field{display:flex;flex-direction:column;gap:6px;font-size:13px;color:#b9c8e8;font-weight:650;min-width:0}
input,select{width:100%;min-width:0;background:#0b1222;color:#fff;border:1px solid #ffffff2e;border-radius:12px;padding:11px 12px;font-size:15px}
.actions{display:flex;flex-wrap:wrap;gap:10px;margin-top:16px}
.actions button{border:0;border-radius:999px;padding:12px 20px;font-weight:800;cursor:pointer;font-size:15px}
#run{background:#f87171;color:#10131c}#demoBtn{background:#ffffff16;color:#e8eefc;border:1px solid #ffffff2e}
.big{font-size:clamp(30px,6vw,52px);font-weight:850;color:#f87171;line-height:1;margin:4px 0 10px;word-break:break-word}
pre{background:#070d1a;border:1px solid #ffffff1c;border-radius:14px;padding:14px;overflow:auto;font-size:12.5px;line-height:1.55;max-height:420px;white-space:pre-wrap;word-break:break-word}
.note{color:#93a7cc;font-size:13.5px;line-height:1.55}footer{color:#7e92ba;font-size:13px;margin-top:20px;text-align:center}
</style></head><body><div class="wrap">
<header><div><h1><span class="num">ara1727</span> Volleyball Rotation Lab</h1><p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs" aria-label="Language"><button type="button" data-lang="en">EN</button><button type="button" data-lang="pt">PT</button><button type="button" data-lang="es">ES</button></nav></header>
<div class="chips"><span class="chip">rotation 4</span><span class="chip">5-1 system</span><span class="chip">W receive</span></div>
<div class="grid">
<section class="card"><div class="court wheel"><button type="button" class="zone z1" data-rot="1">1</button><button type="button" class="zone z2" data-rot="2">2</button><button type="button" class="zone z3" data-rot="3">3</button><button type="button" class="zone z4" data-rot="4">4</button><button type="button" class="zone z5" data-rot="5">5</button><button type="button" class="zone z6" data-rot="6">6</button><span class="hub">↻</span></div><p class="hero-cap" data-i18n="hero"></p>
<h2 style="margin-top:18px" data-i18n="inputs"></h2><div class="fields"><label class="field"><span data-i18n="f_rotation">Rotation</span><select id="in-rotation" name="rotation"><option value="1" data-i18n="o_rotation_1">Rotation 1</option><option value="2" data-i18n="o_rotation_2">Rotation 2</option><option value="3" data-i18n="o_rotation_3">Rotation 3</option><option value="4" data-i18n="o_rotation_4" selected>Rotation 4</option><option value="5" data-i18n="o_rotation_5">Rotation 5</option><option value="6" data-i18n="o_rotation_6">Rotation 6</option></select></label><label class="field"><span data-i18n="f_system">System</span><select id="in-system" name="system"><option value="5-1" data-i18n="o_system_5_1" selected>5-1</option><option value="6-2" data-i18n="o_system_6_2">6-2</option><option value="4-2" data-i18n="o_system_4_2">4-2</option></select></label><label class="field"><span data-i18n="f_formation">Serve receive</span><select id="in-formation" name="formation"><option value="w" data-i18n="o_formation_w" selected>W formation</option><option value="u" data-i18n="o_formation_u">U formation</option><option value="stack" data-i18n="o_formation_stack">Stack</option></select></label><label class="field"><span data-i18n="f_attackFocus">Opponent attack</span><select id="in-attackFocus" name="attackFocus"><option value="left" data-i18n="o_attackFocus_left" selected>Left side</option><option value="middle" data-i18n="o_attackFocus_middle">Middle</option><option value="right" data-i18n="o_attackFocus_right">Right side</option><option value="backRow" data-i18n="o_attackFocus_backRow">Back row</option></select></label><label class="field"><span data-i18n="f_libero">Libero on court</span><select id="in-libero" name="libero"><option value="yes" data-i18n="o_libero_yes" selected>Yes</option><option value="no" data-i18n="o_libero_no">No</option></select></label></div>
<div class="actions"><button type="button" id="run" data-i18n="run"></button><button type="button" id="demoBtn" data-i18n="demo"></button></div>
<p class="note" data-i18n="note"></p></section>
<section class="card"><h2 data-i18n="result"></h2><div class="big" id="big">—</div><pre id="out">…</pre></section>
</div><footer data-i18n="footer"></footer></div>
<script>
const I18N = {"en": {"run": "Run analysis", "demo": "Load demo", "result": "Result", "inputs": "Your inputs", "loading": "Working…", "error": "Could not run: ", "footer": "Local and private · 127.0.0.1 only · no account, no cloud, no telemetry", "note": "Planning aid only — not medical or professional coaching advice. Warm up, respect pain and local rules, and check official sources for competition decisions.", "subtitle": "Spin the rotation, see every overlap before the whistle.", "hero": "Rotation wheel · six zones · front and back rows", "f_rotation": "Rotation", "o_rotation_1": "Rotation 1", "o_rotation_2": "Rotation 2", "o_rotation_3": "Rotation 3", "o_rotation_4": "Rotation 4", "o_rotation_5": "Rotation 5", "o_rotation_6": "Rotation 6", "f_system": "System", "o_system_5_1": "5-1", "o_system_6_2": "6-2", "o_system_4_2": "4-2", "f_formation": "Serve receive", "o_formation_w": "W formation", "o_formation_u": "U formation", "o_formation_stack": "Stack", "f_attackFocus": "Opponent attack", "o_attackFocus_left": "Left side", "o_attackFocus_middle": "Middle", "o_attackFocus_right": "Right side", "o_attackFocus_backRow": "Back row", "f_libero": "Libero on court", "o_libero_yes": "Yes", "o_libero_no": "No"}, "pt": {"run": "Executar análise", "demo": "Carregar demo", "result": "Resultado", "inputs": "Seus dados", "loading": "Processando…", "error": "Não foi possível executar: ", "footer": "Local e privado · só 127.0.0.1 · sem conta, sem nuvem, sem telemetria", "note": "Apenas apoio de planejamento — não é orientação médica nem de treinador profissional. Aqueça, respeite a dor e as regras locais e confira fontes oficiais para decisões de competição.", "subtitle": "Gire a rotação e veja cada sobreposição antes do apito.", "hero": "Roda de rotação · seis zonas · linhas de frente e fundo", "f_rotation": "Rotação", "o_rotation_1": "Rotação 1", "o_rotation_2": "Rotação 2", "o_rotation_3": "Rotação 3", "o_rotation_4": "Rotação 4", "o_rotation_5": "Rotação 5", "o_rotation_6": "Rotação 6", "f_system": "Sistema", "o_system_5_1": "5-1", "o_system_6_2": "6-2", "o_system_4_2": "4-2", "f_formation": "Recepção de saque", "o_formation_w": "Formação W", "o_formation_u": "Formação U", "o_formation_stack": "Empilhada", "f_attackFocus": "Ataque adversário", "o_attackFocus_left": "Ponta esquerda", "o_attackFocus_middle": "Meio", "o_attackFocus_right": "Saída direita", "o_attackFocus_backRow": "Fundo", "f_libero": "Líbero em quadra", "o_libero_yes": "Sim", "o_libero_no": "Não"}, "es": {"run": "Ejecutar análisis", "demo": "Cargar demo", "result": "Resultado", "inputs": "Tus datos", "loading": "Procesando…", "error": "No se pudo ejecutar: ", "footer": "Local y privado · solo 127.0.0.1 · sin cuenta, sin nube, sin telemetría", "note": "Solo apoyo de planificación — no es consejo médico ni de entrenador profesional. Calienta, respeta el dolor y las reglas locales y consulta fuentes oficiales para decisiones de competición.", "subtitle": "Gira la rotación y ve cada solape antes del silbato.", "hero": "Rueda de rotación · seis zonas · filas delantera y trasera", "f_rotation": "Rotación", "o_rotation_1": "Rotación 1", "o_rotation_2": "Rotación 2", "o_rotation_3": "Rotación 3", "o_rotation_4": "Rotación 4", "o_rotation_5": "Rotación 5", "o_rotation_6": "Rotación 6", "f_system": "Sistema", "o_system_5_1": "5-1", "o_system_6_2": "6-2", "o_system_4_2": "4-2", "f_formation": "Recepción de saque", "o_formation_w": "Formación W", "o_formation_u": "Formación U", "o_formation_stack": "Apilada", "f_attackFocus": "Ataque rival", "o_attackFocus_left": "Punta izquierda", "o_attackFocus_middle": "Centro", "o_attackFocus_right": "Salida derecha", "o_attackFocus_backRow": "Fila trasera", "f_libero": "Líbero en cancha", "o_libero_yes": "Sí", "o_libero_no": "No"}};
const ENDPOINT = "/api/rotate";
let lang = localStorage.getItem("ara1727-lang") || "en";
if (!I18N[lang]) lang = "en";
function applyLang(next) {
  lang = I18N[next] ? next : "en";
  localStorage.setItem("ara1727-lang", lang);
  document.documentElement.lang = lang === "pt" ? "pt-BR" : lang;
  document.querySelectorAll("[data-i18n]").forEach(function(el) {
    const v = I18N[lang][el.getAttribute("data-i18n")];
    if (v) el.textContent = v;
  });
  document.querySelectorAll("[data-lang]").forEach(function(b) {
    b.classList.toggle("on", b.getAttribute("data-lang") === lang);
  });
}
document.querySelectorAll("[data-lang]").forEach(function(b) {
  b.addEventListener("click", function() { applyLang(b.getAttribute("data-lang")); });
});
document.querySelectorAll("[data-rot]").forEach(function(b) {
  b.addEventListener("click", function() {
    const sel = document.getElementById("in-rotation");
    if (sel) sel.value = b.getAttribute("data-rot");
    document.querySelectorAll("[data-rot]").forEach(function(x) { x.classList.toggle("on", x === b); });
  });
});
function collect() {
  const data = {};
  document.querySelectorAll("[name]").forEach(function(el) {
    data[el.name] = el.type === "number" ? Number(el.value) : el.value;
  });
  return data;
}
function show(obj) {
  document.getElementById("out").textContent = JSON.stringify(obj, null, 2);
  let big = "—";
  Object.keys(obj).forEach(function(k) {
    if (big === "—" && typeof obj[k] === "number") big = k + ": " + obj[k];
  });
  document.getElementById("big").textContent = big;
}
async function call(path, opts) {
  document.getElementById("out").textContent = I18N[lang].loading;
  try {
    const r = await fetch(path, opts);
    const obj = await r.json();
    if (!r.ok) throw new Error(obj.error || r.status);
    show(obj);
  } catch (e) {
    document.getElementById("out").textContent = I18N[lang].error + e.message;
    document.getElementById("big").textContent = "—";
  }
}
document.getElementById("run").addEventListener("click", function() {
  call(ENDPOINT, {method: "POST", headers: {"Content-Type": "application/json"}, body: JSON.stringify(collect())});
});
document.getElementById("demoBtn").addEventListener("click", function() { call("/api/demo"); });
applyLang(lang);
call("/api/demo");
</script></body></html>
"#;

fn respond(stream: &mut std::net::TcpStream, code: u32, ctype: &str, body: &str) {
    let status = if code == 200 { "200 OK" } else if code == 400 { "400 Bad Request" } else { "404 Not Found" };
    let head = format!("HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                       status, ctype, body.len());
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ara1727 Volleyball Rotation Lab at http://127.0.0.1:{} (Ctrl+C to stop)", PORTA);
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = [0u8; 16384];
        let read = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..read]).to_string();
        let mut parts = req.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let line = head.lines().next().unwrap_or("");
        let mut it = line.split_whitespace();
        let method = it.next().unwrap_or("");
        let path = it.next().unwrap_or("");
        match (method, path) {
            ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", PAGINA),
            ("GET", "/api/health") => respond(&mut stream, 200, "application/json",
                &format!("{{\"ok\":true,\"agente\":\"ara1727\",\"porta\":{}}}", PORTA)),
            ("GET", "/api/demo") => {
                let r = analyze(&demo_input()).expect("demo valid");
                respond(&mut stream, 200, "application/json", &r.to_json());
            }
            ("POST", "/api/rotate") => {
                match parse_input(body).and_then(|inp| analyze(&inp)) {
                    Ok(r) => respond(&mut stream, 200, "application/json", &r.to_json()),
                    Err(e) => respond(&mut stream, 400, "application/json",
                                       &format!("{{\"error\":\"{}\"}}", e.replace('"', "'"))),
                }
            }
            _ => respond(&mut stream, 404, "application/json", "{\"error\":\"not found\"}"),
        }
    }
    Ok(())
}
