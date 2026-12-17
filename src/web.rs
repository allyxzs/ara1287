//! Trilingual page for ARA 1287 (EN default, PT, ES).
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1287 — Commercial Projects Dashboard</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,'Segoe UI',sans-serif;background:radial-gradient(900px 520px at 10% -10%,#312e81,transparent),radial-gradient(820px 520px at 112% 112%,#0c2a4d,transparent),#0a0a1c;color:#eef0ff}
.wrap{max-width:1180px;margin:auto;padding:22px}
header{display:flex;flex-wrap:wrap;gap:12px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#eef0ff;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#818cf8,#38bdf8);color:#10101e}
h1{font-size:clamp(30px,5vw,54px);margin:20px 0 4px;line-height:1.05}
.sub{color:#b9bce0;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(180px,1fr));gap:14px;margin-top:18px}
.kpi{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:22px;padding:18px;backdrop-filter:blur(12px)}
.kpi small{display:block;color:#818cf8;font-weight:800;letter-spacing:.06em;text-transform:uppercase;font-size:12px}
.kpi b{font-size:clamp(26px,4vw,40px);display:block;margin-top:6px;overflow-wrap:anywhere}
.bar{height:12px;border-radius:99px;background:rgba(255,255,255,.15);overflow:hidden;margin-top:10px}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#818cf8,#38bdf8)}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:rgba(0,0,0,.35);color:#eef0ff;padding:14px;font-family:ui-monospace,monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#818cf8,#38bdf8);color:#10101e;cursor:pointer;margin-top:12px}
.note{color:#b9bce0;font-size:14px;line-height:1.55;margin-top:16px}
.chip{display:inline-block;border-radius:999px;padding:4px 12px;font-size:12px;font-weight:800;background:rgba(255,255,255,.12)}
@media(max-width:640px){.wrap{padding:14px}.card{padding:16px}}

.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(230px,1fr));gap:14px}
.proj{border-radius:22px;padding:18px;background:rgba(255,255,255,.06);border:2px solid rgba(255,255,255,.14);cursor:pointer}
.proj.sel{border-color:#818cf8;box-shadow:0 0 24px rgba(129,140,248,.45)}
.ring{width:104px;height:104px;border-radius:50%;display:grid;place-items:center;margin:12px auto}
.ring i{width:78px;height:78px;border-radius:50%;background:#12122b;display:grid;place-items:center;font-style:normal;font-weight:800;font-size:20px}
.proj h3{margin:0;text-align:center}.proj .row{display:flex;flex-wrap:wrap;gap:8px;justify-content:center;margin-top:8px}
.st-on_track{background:rgba(52,211,153,.25)}.st-at_risk{background:rgba(251,191,36,.3)}.st-over_budget{background:rgba(248,113,113,.35)}.st-done{background:rgba(56,189,248,.3)}
.detailgrid{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:14px}
.detailgrid div{background:rgba(255,255,255,.06);border-radius:18px;padding:16px}
.detailgrid small{color:#a5b4fc;font-weight:800;text-transform:uppercase;font-size:11px;letter-spacing:.05em}
.detailgrid b{display:block;font-size:26px;margin-top:5px;overflow-wrap:anywhere}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1287</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>

<section class="kpis">
<div class="kpi"><small data-i18n="k_budget"></small><b id="k-budget">–</b></div>
<div class="kpi"><small data-i18n="k_spent"></small><b id="k-spent">–</b><div class="bar"><i id="k-spent-bar"></i></div></div>
<div class="kpi"><small data-i18n="k_progress"></small><b id="k-progress">–</b></div>
<div class="kpi"><small data-i18n="k_goal"></small><b id="k-goal">–</b><div class="bar"><i id="k-goal-bar"></i></div></div>
</section>
<section class="card"><h2 data-i18n="portfolio"></h2><div class="grid" id="grid"></div></section>
<section class="card"><h2><span data-i18n="detail"></span> — <span id="d-name">–</span></h2><div class="detailgrid" id="detail"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={"en":{"title":"Commercial Projects Dashboard","subtitle":"A violet-blue portfolio panel for commercial projects: budget burn versus progress, forecast final cost, revenue-goal pace and health — private and offline.","k_budget":"Portfolio budget","k_spent":"Spent","k_progress":"Weighted progress","k_goal":"Revenue goal reached","portfolio":"Project portfolio","detail":"Selected project","forecast":"Forecast final cost","remaining":"Budget remaining","margin":"Earned minus spent","health":"Health","progress":"Progress","budget_use":"Budget used","goal":"Goal reached","tryhint":"Paste JSON like the example ({\"projects\":[...]}) with budget, spent, progress (0–100), target and earned, then analyze locally.","analyze":"Analyze portfolio","ok":"Portfolio updated.","err":"Invalid JSON or values.","on_track":"on track","at_risk":"at risk","over_budget":"over budget","done":"done","limits":"Honest limits: a local portfolio organizer over numbers you provide. Forecasts assume the current burn rate continues; this is not accounting, financial advice or a guarantee of results.","try":"Analyze your portfolio"},"pt":{"title":"Painel de Projetos Comerciais","subtitle":"Painel de carteira azul-violeta para projetos comerciais: consumo de orçamento versus progresso, custo final previsto, ritmo da meta de receita e saúde — privado e offline.","k_budget":"Orçamento da carteira","k_spent":"Gasto","k_progress":"Progresso ponderado","k_goal":"Meta de receita atingida","portfolio":"Carteira de projetos","detail":"Projeto selecionado","forecast":"Custo final previsto","remaining":"Orçamento restante","margin":"Ganho menos gasto","health":"Saúde","progress":"Progresso","budget_use":"Orçamento usado","goal":"Meta atingida","tryhint":"Cole JSON como o exemplo ({\"projects\":[...]}) com budget, spent, progress (0–100), target e earned, e analise localmente.","analyze":"Analisar carteira","ok":"Carteira atualizada.","err":"JSON ou valores inválidos.","on_track":"no rumo","at_risk":"em risco","over_budget":"acima do orçamento","done":"concluído","limits":"Limites honestos: organizador local de carteira a partir de números que você fornece. As previsões supõem que o ritmo atual de gasto continua; não é contabilidade, aconselhamento financeiro nem garantia de resultados.","try":"Analise sua carteira"},"es":{"title":"Panel de Proyectos Comerciales","subtitle":"Panel de cartera azul violeta para proyectos comerciales: consumo de presupuesto frente a avance, coste final previsto, ritmo de la meta de ingresos y salud — privado y sin conexión.","k_budget":"Presupuesto de la cartera","k_spent":"Gastado","k_progress":"Avance ponderado","k_goal":"Meta de ingresos alcanzada","portfolio":"Cartera de proyectos","detail":"Proyecto seleccionado","forecast":"Coste final previsto","remaining":"Presupuesto restante","margin":"Ganado menos gastado","health":"Salud","progress":"Avance","budget_use":"Presupuesto usado","goal":"Meta alcanzada","tryhint":"Pega JSON como el ejemplo ({\"projects\":[...]}) con budget, spent, progress (0–100), target y earned, y analiza localmente.","analyze":"Analizar cartera","ok":"Cartera actualizada.","err":"JSON o valores no válidos.","on_track":"en rumbo","at_risk":"en riesgo","over_budget":"sobre el presupuesto","done":"terminado","limits":"Límites honestos: organizador local de cartera a partir de números que aportas. Las previsiones suponen que el ritmo actual de gasto continúa; no es contabilidad, asesoramiento financiero ni garantía de resultados.","try":"Analiza tu cartera"}};
const LANGKEY="ara1287-lang";
let lang=localStorage.getItem("ara1287-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;

function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem(LANGKEY,lang);apply();});
function money(v){return v.toLocaleString(lang==="en"?"en-US":lang==="pt"?"pt-BR":"es-ES",{maximumFractionDigits:0});}
function esc(s){return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;");}

function render(){const t=I18N[lang];
 document.getElementById("k-budget").textContent=money(data.total_budget);
 document.getElementById("k-spent").textContent=money(data.total_spent);
 document.getElementById("k-spent-bar").style.width=Math.min(100,data.total_spent/data.total_budget*100)+"%";
 document.getElementById("k-progress").textContent=data.weighted_progress.toFixed(1)+"%";
 document.getElementById("k-goal").textContent=data.goal_pct.toFixed(1)+"%";
 document.getElementById("k-goal-bar").style.width=Math.min(100,data.goal_pct)+"%";
 document.getElementById("grid").innerHTML=data.ranking.map((p,i)=>
  '<article class="proj'+(i===sel?" sel":"")+'" data-i="'+i+'"><h3>'+esc(p.project)+'</h3>'+
  '<div class="ring" style="background:conic-gradient(#818cf8 '+(p.progress*3.6)+'deg,rgba(255,255,255,.14) 0)"><i>'+p.progress.toFixed(0)+'%</i></div>'+
  '<div class="row"><span class="chip st-'+p.status+'">'+t[p.status]+'</span><span class="chip">'+t.health+' '+p.health.toFixed(0)+'</span></div>'+
  '<div class="bar"><i style="width:'+Math.min(100,p.budget_use_pct)+'%"></i></div>'+
  '<p class="note">'+t.budget_use+' '+p.budget_use_pct.toFixed(1)+'% · '+money(p.spent)+' / '+money(p.budget)+'</p></article>').join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});
 const p=data.ranking[sel];document.getElementById("d-name").textContent=p.project;
 const cells=[[t.forecast,money(p.forecast)],[t.remaining,money(p.remaining)],[t.margin,money(p.margin)],
  [t.goal,p.goal_pct.toFixed(1)+"%"],[t.health,p.health.toFixed(1)+" / 100"],[t.progress,p.progress.toFixed(0)+"%"]];
 document.getElementById("detail").innerHTML=cells.map(c=>'<div><small>'+c[0]+'</small><b>'+c[1]+'</b></div>').join("");}
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/panel",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0;data=await r.json();sel=0;render();document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({projects:[{project:"Aurora Storefront",budget:120000,spent:68400,progress:62,target:210000,earned:118000}]},null,2);
apply();
</script></body></html>
"#;
