/* Public, read-only latest-release lookup. No API token or external script. */
(() => {
  "use strict";
  const REPO = "https://github.com/Exocore-Organization/ExoMotion";
  const API = "https://api.github.com/repos/Exocore-Organization/ExoMotion/releases/latest";
  const PINNED = "v1.1.13";
  const TTL = 120000;
  const KEY = "exomotion-stable-release-v3";
  const TAG = /^v(0|[1-9]\d{0,5})\.(0|[1-9]\d{0,5})\.(0|[1-9]\d{0,5})$/;
  const SHA = /^sha256:[0-9a-f]{64}$/;
  const spec = tag => [
    ["Android · ARM 64-bit", "ExoMotion-64bit-release.apk", "Verify APK signer"],
    ["Android · ARM 32-bit", "ExoMotion-32bit-release.apk", "Verify APK signer"],
    ["Android · Intel x86_64", "ExoMotion-x86_64-release.apk", "Verify APK signer"],
    ["Android · Intel x86", "ExoMotion-x86-release.apk", "Verify APK signer"],
    ["Windows · x64", "ExoMotion.exe", "Verify publisher"],
    ["Linux · amd64 DEB", "exomotion_" + tag.slice(1) + "-1_amd64.deb", "Verify publisher"],
    ["Linux · i386 DEB", "exomotion_" + tag.slice(1) + "-1_i386.deb", "Verify publisher"]
  ];
  const optional = [
    ["Linux · amd64 standalone", "exomotion-linux-amd64", "Verify publisher"],
    ["Linux · i386 standalone", "exomotion-linux-i386", "Verify publisher"]
  ];
  const version = tag => TAG.test(tag) ? tag.slice(1).split(".").map(Number) : null;
  const compare = (a,b) => {
    const x=version(a), y=version(b);
    if (!x || !y) return -1;
    for (let i=0;i<3;i++) if (x[i]!==y[i]) return x[i]-y[i];
    return 0;
  };
  function validate(data) {
    if (!data || data.draft !== false || data.prerelease !== false || !TAG.test(data.tag_name)
        || compare(data.tag_name,PINNED)<0 || !Array.isArray(data.assets)) return null;
    const tag=data.tag_name, rows=[];
    // Deliberately select exact complete installer names, never .exodelta
    // files, manifests, debug builds or arbitrary names with a shared prefix.
    const entries = [...spec(tag), ...optional.filter(([,name]) => data.assets.some(a=>a && a.name===name))];
    for (const [device,name,signature] of entries) {
      const matches=data.assets.filter(a => a && a.name===name);
      if (matches.length!==1) return null;
      const a=matches[0], url=REPO+"/releases/download/"+tag+"/"+name;
      if (a.state!=="uploaded" || a.browser_download_url!==url ||
          !Number.isSafeInteger(a.size) || a.size<=0 || a.size>1073741824 ||
          typeof a.digest!=="string" || !SHA.test(a.digest)) return null;
      rows.push({device,name,signature,url,size:a.size,digest:a.digest});
    }
    return {tag,rows};
  }
  // Expose pure validation to Node tests only.
  if (typeof module==="object" && module.exports) { module.exports={validate,spec,compare,PINNED,REPO}; return; }
  const versionNodes=Array.from(document.querySelectorAll("[data-release-version]"));
  const status=document.querySelector("#release-status");
  const marker=document.querySelector("#release-table-marker");
  const digestMarker=document.querySelector("#release-checksum-marker");
  if (!versionNodes.length && !status) return;
  let busy=false, lastAttempt=0, retryTimer=null, displayedTag=PINNED;
  function element(name,text) {
    const e=document.createElement(name);
    if (text!==undefined) e.textContent=text;
    return e;
  }
  function render(release, cached) {
    // An older API response must never revert already validated newer links.
    if (compare(release.tag,displayedTag)<0) return;
    displayedTag=release.tag;
    const table=marker?.nextElementSibling?.querySelector("tbody") || (marker?.nextElementSibling?.tagName==="TABLE" ? marker.nextElementSibling.querySelector("tbody") : null);
    if (marker && !table) throw new Error("Download table unavailable");
    const rows=document.createDocumentFragment(), checks=document.createDocumentFragment();
    for (const r of release.rows) {
      const tr=element("tr"), td=element("td"), a=element("a",r.name);
      a.href=r.url; a.rel="noopener"; td.append(a);
      tr.append(element("td",r.device), td, element("td",(r.size/1048576).toFixed(1)+" MiB ("+r.size.toLocaleString("en-US")+" bytes)"),element("td",r.signature));rows.append(tr);
      const p=element("p");p.append(element("strong",r.name),element("br"),element("code",r.digest.slice(7)));checks.append(p);
    }
    if (table) table.replaceChildren(rows);
    if (digestMarker) {
      while(digestMarker.nextElementSibling) digestMarker.nextElementSibling.remove();
      digestMarker.after(checks);
    }
    for (const el of versionNodes) el.textContent=release.tag;
    if (status) status.textContent=(cached?"Recently checked GitHub: ":"Latest stable release: ")+release.tag+" · sizes and SHA-256 verified from GitHub's uploaded asset metadata.";
  }
  function cache() {
    try {
      const c=JSON.parse(sessionStorage.getItem(KEY)||"null");
      if (c&&Number.isFinite(c.at)&&Date.now()-c.at>=0&&Date.now()-c.at<TTL) {
        const valid=validate(c.data);if(valid)return valid;
      }
    } catch (_) {}
    return null;
  }
  async function refresh(force=false, retry=0) {
    if (busy) return;
    if (!force) {
      const cached=cache();if(cached){render(cached,true);return;}
      if (lastAttempt && Date.now()-lastAttempt<TTL) return;
    }
    if(retryTimer!==null){clearTimeout(retryTimer);retryTimer=null;}
    busy=true;lastAttempt=Date.now();
    if(status) status.textContent="Checking GitHub automatically… Verified "+displayedTag+" download information stays available while checking.";
    const controller=new AbortController(), timer=setTimeout(()=>controller.abort(),10000);
    try {
      // Bypass both the browser's HTTP cache and our session cache on the
      // actual Downloads entry page so no manual refresh is required.
      const response=await fetch(API,{headers:{Accept:"application/vnd.github+json"},credentials:"omit",cache:"no-store",signal:controller.signal});
      if(!response.ok) throw new Error("GitHub unavailable");
      const data=await response.json(), release=validate(data);
      if(!release || compare(release.tag,displayedTag)<0) throw new Error("Latest release is missing verified official assets or older than displayed");
      render(release,false);
      try {sessionStorage.setItem(KEY,JSON.stringify({at:Date.now(),data}));}catch(_){}
    }catch(_){
      if(status) {
        status.textContent="Could not check GitHub just now. Verified "+displayedTag+" download information remains available; the page will retry automatically.";
        // Bounded retries for a temporary network error or republished assets.
        if(retry<2 && document.visibilityState!=="hidden") retryTimer=setTimeout(()=>refresh(true,retry+1),retry===0?1500:5000);
        else status.textContent="Could not check GitHub just now. Verified "+displayedTag+" downloads remain available; reconnect or use the official latest-release link.";
      }
    }finally{clearTimeout(timer);busy=false;}
  }
  if(status){
    const b=element("button","Refresh release info");b.type="button";b.className="release-refresh";
    status.after(b);b.addEventListener("click",()=>refresh(true));
  }
  // Cached metadata can render immediately while the page-load request runs.
  // The Downloads page always verifies against current GitHub metadata.
  const cachedOnLoad=cache();
  if(cachedOnLoad) render(cachedOnLoad,true);
  refresh(Boolean(status));
  document.addEventListener("visibilitychange",()=>{if(document.visibilityState==="visible" && Date.now()-lastAttempt>=TTL)refresh(Boolean(status));});
  window.addEventListener("online",()=>refresh(true));
  setInterval(()=>{if(document.visibilityState==="visible")refresh(Boolean(status));},120000);
})();
