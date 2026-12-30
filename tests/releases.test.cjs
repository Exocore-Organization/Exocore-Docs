const assert=require("node:assert/strict");
const {validate,spec,compare,PINNED,REPO}=require("../public/releases.js");
function fixture(tag="v2.0.0") {
  return {draft:false,prerelease:false,tag_name:tag,assets:spec(tag).map((r,i)=>({name:r[1],state:"uploaded",size:1000+i,digest:"sha256:"+"a".repeat(64),browser_download_url:REPO+"/releases/download/"+tag+"/"+r[1]}))};
}
const fresh=validate(fixture());
assert.equal(fresh.tag,"v2.0.0");
assert.equal(fresh.rows.length,9);
assert.ok(fresh.rows.some(r=>r.name==="exomotion_2.0.0-1_amd64.deb"));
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
assert.equal(validate(validWithExtras).rows.length,9);
console.log("Latest stable release validation: version, exact filenames, size, digest, canonical URL, missing/duplicate/unsafe assets passed");
