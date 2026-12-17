//! Trilingual page for ARA 1391 (EN default, PT, ES): violet-horizon
//! scenario timeline as hero + storyline chapters. No CDN, no external assets.
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1391 — Guide to Possible Futures</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(1000px 520px at 50% 115%,#7c3aed88,transparent),radial-gradient(760px 420px at 8% -12%,#4c1d95,transparent),radial-gradient(700px 420px at 108% 0%,#86198f55,transparent),#120722;color:#f5f0ff}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.18);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#e9d5ff;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#8b5cf6,#e879f9);color:#1e0733}
h1{font-size:clamp(30px,5vw,54px);margin:20px 0 4px;line-height:1.05}.sub{color:#d8c7f5;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.15);border-radius:28px;padding:22px;backdrop-filter:blur(14px);margin-top:18px;box-shadow:0 24px 60px rgba(0,0,0,.35)}
.tlscroll{overflow-x:auto;padding:6px 2px 2px}.tl{position:relative;min-width:600px;height:230px}
.tl:before{content:"";position:absolute;left:2%;right:2%;top:50%;height:6px;border-radius:99px;background:linear-gradient(90deg,#6d28d9,#a78bfa,#e879f9);box-shadow:0 0 24px #8b5cf6aa}
.node{position:absolute;top:50%;transform:translate(-50%,-50%);width:30px;height:30px;border-radius:50%;border:3px solid #ede9fe;background:#7c3aed;cursor:pointer;box-shadow:0 0 18px #a78bfa;z-index:2}
.node.sel{background:#e879f9;width:40px;height:40px;box-shadow:0 0 30px #e879f9}
.tag{position:absolute;transform:translateX(-50%);width:150px;text-align:center;cursor:pointer}
.tag.up{bottom:calc(50% + 34px)}.tag.down{top:calc(50% + 34px)}
.tag b{display:block;font-size:24px;color:#fff}.tag span{display:block;font-size:13px;color:#d8c7f5;line-height:1.3}
.tag.sel span{color:#f0abfc;font-weight:700}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:14px}
.stat{border-radius:22px;padding:18px;background:rgba(139,92,246,.14);border:1px solid rgba(167,139,250,.4)}
.stat small{color:#c4b5fd;font-weight:700;text-transform:uppercase;letter-spacing:.06em}.stat b{display:block;font-size:40px;margin-top:6px}
.detail{display:grid;grid-template-columns:repeat(auto-fit,minmax(230px,1fr));gap:16px}
.big{font-size:56px;font-weight:800;line-height:1}.violet{color:#a78bfa}.lilac{color:#f0abfc}
.bar{height:12px;border-radius:99px;background:rgba(255,255,255,.15);margin-top:10px;overflow:hidden}.bar i{display:block;height:100%}
.chips{display:flex;flex-wrap:wrap;gap:8px;margin-top:8px}.chip{border:1px solid rgba(196,181,253,.5);background:rgba(139,92,246,.18);border-radius:999px;padding:6px 12px;font-size:14px}
.row{display:flex;flex-wrap:wrap;gap:10px;align-items:center;justify-content:space-between;padding:14px 16px;border-radius:18px;background:rgba(255,255,255,.06);margin-top:10px;cursor:pointer;border:1px solid transparent}
.row.sel{border-color:#e879f9;background:rgba(232,121,249,.12)}
.badge{border-radius:999px;padding:4px 12px;font-size:13px;font-weight:800;background:rgba(139,92,246,.3);color:#ede9fe}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(255,255,255,.22);background:#180a30;color:#f5f0ff;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#8b5cf6,#e879f9);color:#1e0733;cursor:pointer;margin-top:12px}
.note{color:#cdbcf0;font-size:14px;line-height:1.55;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1391</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><h2 data-i18n="timeline"></h2>
<div class="tlscroll"><div class="tl" id="tl"></div></div>
<h3><span data-i18n="chapter"></span> <span id="chnum">–</span> · <span id="chtitle">–</span> (<span id="chyear">–</span>)</h3>
<div class="detail">
<div><small data-i18n="tension"></small><div class="big violet" id="tension">–</div><div class="bar"><i id="tbar" style="background:linear-gradient(90deg,#6d28d9,#a78bfa)"></i></div>
<p class="note"><span data-i18n="uncertainty"></span> <span id="unc">–</span> · <span data-i18n="impact"></span> <span id="imp">–</span></p></div>
<div><small data-i18n="richness"></small><div class="big lilac" id="richness">–</div><div class="bar"><i id="rbar" style="background:linear-gradient(90deg,#c026d3,#f0abfc)"></i></div>
<p class="note"><span data-i18n="theme"></span>: <strong id="theme">–</strong><br><span data-i18n="driver"></span>: <strong id="driver">–</strong></p></div>
<div><small data-i18n="signals"></small><div class="chips" id="signals"></div>
<p class="note" data-i18n="actors"></p><div class="chips" id="actors"></div></div>
</div></section>
<section class="card"><h2 data-i18n="summary"></h2><div class="stats" id="stats"></div></section>
<section class="card"><h2 data-i18n="chapters"></h2><div id="rows"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="guide_btn"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Guide to Possible Futures",subtitle:"Stories and storylines of possible futures on a violet horizon: place each scenario on the timeline, feel its narrative tension and richness — private and offline.",timeline:"Scenario timeline",chapters:"Storyline chapters",chapter:"Chapter",summary:"Guide summary",count:"Scenarios",mean_tension:"Mean tension",mean_richness:"Mean richness",farthest:"Farthest horizon",tension:"Narrative tension",richness:"Narrative richness",near:"near horizon",mid:"mid horizon",far:"far horizon",theme:"Theme",driver:"Driver",signals:"Signals to watch",actors:"Actors in the story",year:"Year",uncertainty:"Uncertainty",impact:"Impact",try:"Guide your own scenarios",tryhint:"Paste JSON like the example ({\"scenarios\":[...]}) with uncertainty and impact from 0 to 10 and build your guide locally.",guide_btn:"Build guide",ok:"Guide updated.",err:"Invalid JSON, year or scores (0–10).",limits:"Honest limits: scenarios here are stories and storylines of possible futures — they are NOT predictions, and they do not replace professional planning, foresight work or expert advice."},
pt:{title:"Guia de Futuros Possíveis",subtitle:"Histórias e roteiros de futuros possíveis num horizonte violeta: coloque cada cenário na linha do tempo, sinta sua tensão e riqueza narrativa — privado e offline.",timeline:"Linha do tempo de cenários",chapters:"Capítulos do roteiro",chapter:"Capítulo",summary:"Resumo do guia",count:"Cenários",mean_tension:"Tensão média",mean_richness:"Riqueza média",farthest:"Horizonte mais distante",tension:"Tensão narrativa",richness:"Riqueza narrativa",near:"horizonte próximo",mid:"horizonte médio",far:"horizonte distante",theme:"Tema",driver:"Motor de mudança",signals:"Sinais para observar",actors:"Atores da história",year:"Ano",uncertainty:"Incerteza",impact:"Impacto",try:"Guie seus próprios cenários",tryhint:"Cole JSON como o exemplo ({\"scenarios\":[...]}) com incerteza e impacto de 0 a 10 e monte seu guia localmente.",guide_btn:"Montar guia",ok:"Guia atualizado.",err:"JSON, ano ou notas inválidas (0–10).",limits:"Limites honestos: os cenários aqui são histórias e roteiros de futuros possíveis — NÃO são previsões e não substituem planejamento profissional, trabalho de prospectiva nem aconselhamento especializado."},
es:{title:"Guía de Futuros Posibles",subtitle:"Historias y guiones de futuros posibles en un horizonte violeta: coloca cada escenario en la línea de tiempo, siente su tensión y riqueza narrativa — privado y sin conexión.",timeline:"Línea de tiempo de escenarios",chapters:"Capítulos del guion",chapter:"Capítulo",summary:"Resumen de la guía",count:"Escenarios",mean_tension:"Tensión media",mean_richness:"Riqueza media",farthest:"Horizonte más lejano",tension:"Tensión narrativa",richness:"Riqueza narrativa",near:"horizonte cercano",mid:"horizonte medio",far:"horizonte lejano",theme:"Tema",driver:"Motor de cambio",signals:"Señales para observar",actors:"Actores de la historia",year:"Año",uncertainty:"Incertidumbre",impact:"Impacto",try:"Guía tus propios escenarios",tryhint:"Pega JSON como el ejemplo ({\"scenarios\":[...]}) con incertidumbre e impacto de 0 a 10 y arma tu guía localmente.",guide_btn:"Armar guía",ok:"Guía actualizada.",err:"JSON, año o notas no válidas (0–10).",limits:"Límites honestos: los escenarios aquí son historias y guiones de futuros posibles — NO son predicciones y no sustituyen la planificación profesional, el trabajo de prospectiva ni el asesoramiento especializado."}};
let lang=localStorage.getItem("ara1391-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
function esc(s){return String(s).replace(/[&<>"']/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]));}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang],cs=data.chapters,c=cs[sel];
 const min=Math.min(...cs.map(x=>x.year)),max=Math.max(...cs.map(x=>x.year)),span=Math.max(1,max-min);
 document.getElementById("tl").innerHTML=cs.map((x,i)=>{const p=6+(x.year-min)/span*88;
  return '<button class="node'+(i===sel?" sel":"")+'" data-i="'+i+'" style="left:'+p+'%" aria-label="'+esc(x.title)+'"></button>'
  +'<div class="tag '+(i%2?"down":"up")+(i===sel?" sel":"")+'" data-i="'+i+'" style="left:'+p+'%"><b>'+x.year+'</b><span>'+esc(x.title)+'</span></div>';}).join("");
 document.getElementById("chnum").textContent=c.chapter;
 document.getElementById("chtitle").textContent=c.title;
 document.getElementById("chyear").textContent=c.year+" · "+t[c.band];
 document.getElementById("tension").textContent=c.tension.toFixed(2);
 document.getElementById("tbar").style.width=(c.tension*10)+"%";
 document.getElementById("richness").textContent=c.richness.toFixed(2);
 document.getElementById("rbar").style.width=(c.richness*10)+"%";
 document.getElementById("unc").textContent=c.uncertainty;
 document.getElementById("imp").textContent=c.impact;
 document.getElementById("theme").textContent=c.theme||"—";
 document.getElementById("driver").textContent=c.driver||"—";
 document.getElementById("signals").innerHTML=c.signals.map(s=>'<span class="chip">'+esc(s)+"</span>").join("")||"—";
 document.getElementById("actors").innerHTML=c.actors.map(s=>'<span class="chip">'+esc(s)+"</span>").join("")||"—";
 document.getElementById("stats").innerHTML=[[t.count,data.count],[t.mean_tension,data.mean_tension.toFixed(2)],[t.mean_richness,data.mean_richness.toFixed(2)],[t.farthest,data.farthest_year]]
  .map(x=>'<div class="stat"><small>'+x[0]+"</small><b>"+x[1]+"</b></div>").join("");
 document.getElementById("rows").innerHTML=cs.map((x,i)=>'<div class="row'+(i===sel?" sel":"")+'" data-i="'+i+'"><span><strong>'+x.chapter+". "+esc(x.title)+"</strong> · "+x.year+"</span>"
  +'<span class="badge">'+t[x.band]+'</span><span>'+t.tension+" "+x.tension.toFixed(2)+" · "+t.richness+" "+x.richness.toFixed(2)+"</span></div>").join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1391-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/guide",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({"scenarios":[{"title":"The Quiet Grid","year":2028,"theme":"energy","driver":"community solar cooperatives","uncertainty":6,"impact":7,"signals":["rooftop auctions","battery sharing"],"actors":["neighborhoods","grid operators"]}]},null,2);
apply();
</script></body></html>
"#;
