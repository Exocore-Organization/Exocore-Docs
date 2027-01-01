const assert=require("node:assert/strict");
const {validate,spec,compare,PINNED,REPO}=require("../public/releases.js");
const [major,minor,patch]=PINNED.slice(1).split(".").map(Number);
const nextTag="v"+[major,minor,patch+1].join(".");
function fixture(tag=nextTag) {
  return {draft:false,prerelease:false,tag_name:tag,assets:spec(tag).map((r,i)=>({name:r[1],state:"uploaded",size:1000+i,digest:"sha256:"+"a".repeat(64),browser_download_url:REPO+"/releases/download/"+tag+"/"+r[1]}))};
}
const fresh=validate(fixture());
assert.equal(fresh.tag,nextTag);
assert.equal(fresh.rows.length,7);
assert.ok(fresh.rows.some(r=>r.name==="exomotion_"+nextTag.slice(1)+"-1_amd64.deb"));
assert.equal(validate(fixture(PINNED)).tag,PINNED);
assert.ok(compare("v1.10.0","v1.9.9")>0);
assert.equal(validate(fixture("v1.0.0")),null);
for (const mutate of [
  d=>d.draft=true,d=>d.prerelease=true,d=>d.tag_name="v2.0.0<script>",
  d=>d.assets[0].browser_download_url="https://evil.invalid/ExoMotion.apk",
  d=>d.assets[0].digest="sha256:bad",d=>d.assets[0].state="new",d=>d.assets[0].size=-1,
  d=>d.assets.pop(),d=>d.assets.push({...d.assets[0]}),
  d=>d.assets[0].name="ExoMotion-64bit-debug.apk"
]){const d=fixture();mutate(d);assert.equal(validate(d),null);}
const validWithExtras=fixture();validWithExtras.assets.push({name:"unknown.bin"});
assert.equal(validate(validWithExtras).rows.length,7);
const withDeltas=fixture(nextTag);
for(const name of [
  "ExoMotion-64bit-release-"+PINNED+"-to-"+nextTag+"-"+"b".repeat(64)+".exodelta",
  "Desktop-windows-x64-"+PINNED+"-to-"+nextTag+"-"+"b".repeat(64)+".exodelta",
  "Desktop-deb-amd64-"+PINNED+"-to-"+nextTag+"-"+"b".repeat(64)+".exodelta",
  "APK-DELTAS-"+PINNED+"-to-"+nextTag+"-release.json","DESKTOP-DELTAS-"+PINNED+"-to-"+nextTag+".json",
  "ExoMotion-64bit-debug.apk"
]) withDeltas.assets.push({name,state:"uploaded",size:1,digest:"sha256:"+"b".repeat(64),browser_download_url:REPO+"/releases/download/"+nextTag+"/"+name});
assert.deepEqual(validate(withDeltas).rows.map(r=>r.name),spec(nextTag).map(r=>r[1]));
withDeltas.assets=withDeltas.assets.filter(a=>a.name!=="ExoMotion.exe");
assert.equal(validate(withDeltas),null,"Windows delta must never substitute for missing full EXE");
console.log("Latest stable release validation: version, exact filenames, size, digest, canonical URL, missing/duplicate/unsafe assets passed");

// Actual published v1.1.13 metadata. Seven installers, no current deltas.
const official=require("./release-v1.1.13.json");
const f=require("node:fs"), p=require("node:path");
const docs=name=>f.readFileSync(p.join(__dirname,"../Exomotion",name),"utf8");
assert.equal(official.tag_name,PINNED);
const verified=validate(official);
assert.equal(verified.rows.length,7);
for (const a of verified.rows) {
  for (const name of ["Home.md","README.md"]) {
    const md=docs(name);
    assert.ok(md.includes(a.url),name+" missing URL "+a.name);
    assert.ok(md.includes(a.size.toLocaleString("en-US")+" bytes"),name+" missing size "+a.name);
    assert.ok(md.includes(a.digest.slice(7)),name+" missing digest "+a.name);
  }
}
assert.equal(official.assets.filter(a=>a.name.endsWith(".exodelta")).length,0);
const historical=require("./release-v1.1.7.json");
const patchAssets=historical.assets.filter(a=>a.name.endsWith(".exodelta"));
assert.equal(patchAssets.length,18);
for (const a of patchAssets) {
  const md=docs("delta-updates.md");
  assert.ok(md.includes(a.browser_download_url),"missing patch URL");
  assert.ok(md.includes(a.size.toLocaleString("en-US")+" bytes"),"missing patch size");
  assert.ok(md.includes(a.digest.slice(7)),"missing patch digest");
}
console.log("Pinned release: 7 installers match offline URLs, exact sizes and SHA-256; 18 historical deltas remain documented.");

// Standalone packages are optional; a newer seven-installer release must not be rejected.
const newer=fixture(nextTag), standalone="exomotion-linux-amd64";
newer.assets.push({name:standalone,state:"uploaded",size:1234,digest:"sha256:"+"c".repeat(64),browser_download_url:REPO+"/releases/download/"+nextTag+"/"+standalone});
assert.equal(validate(newer).rows.length,8);
newer.assets.at(-1).digest="sha256:invalid";
assert.equal(validate(newer),null);


// Exercise the real startup path: a fresh but previous/current session cache
// must never suppress a network lookup on Downloads on an ordinary page load.
(async()=>{
  const vm=require("node:vm");
  const freshFixture=fixture(nextTag);
  const badge={textContent:PINNED};
  const statusNode={textContent:"",after(){}};
  function elem(tag){return {tagName:tag.toUpperCase(),children:[],textContent:"",
    append(...nodes){this.children.push(...nodes)},replaceChildren(child){this.children=child.children},
    addEventListener(){}};}
  const body=elem("tbody");
  const marker={nextElementSibling:{querySelector(){return body;}}};
  let calls=0, fetchOpts=null;
  const sandbox={
    document:{visibilityState:"visible",querySelectorAll(){return [badge]},querySelector(q){
      return q==="#release-status"?statusNode:q==="#release-table-marker"?marker:null;
    },createElement:elem,createDocumentFragment(){return elem("fragment")},addEventListener(){}},
    window:{addEventListener(){}},sessionStorage:{getItem(){return JSON.stringify({at:Date.now(),data:official})},setItem(){}},
    fetch:async(url,opts)=>{calls++;fetchOpts=opts;assert.ok(url.endsWith("/releases/latest"));return {ok:true,json:async()=>freshFixture}},
    AbortController,Date,setTimeout:()=>1,clearTimeout(){},setInterval:()=>1
  };
  vm.runInNewContext(f.readFileSync(p.join(__dirname,"../public/releases.js"),"utf8"),sandbox);
  await new Promise(resolve=>setImmediate(resolve));
  assert.equal(calls,1,"Opening Downloads should fetch without clicks despite a valid session cache");
  assert.equal(fetchOpts.cache,"no-store");
  assert.equal(badge.textContent,nextTag);
  assert.ok(statusNode.textContent.includes("Latest stable release: "+nextTag));
  assert.equal(body.children.length,7);
  assert.ok(body.children.every(tr=>tr.children[1].children[0].href.includes("/"+nextTag+"/")));
  console.log("Page startup regression: automatically bypasses a fresh stale cache and replaces all 7 links plus version badge.");
})().catch(err=>{console.error(err);process.exitCode=1});
