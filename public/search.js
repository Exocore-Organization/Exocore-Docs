// Only used by the static export. The Rust server handles queries directly.
const query = (new URLSearchParams(location.search).get("q") || "").trim().slice(0, 80);
document.querySelector('input[name="q"]').value = query;
const alternate = document.querySelector(".language");
alternate.search = new URLSearchParams({q: query});
const term = query.toLowerCase();
const words = term.split(/\s+/).slice(0, 10);
const matches = document.querySelector("#matches");
const score = link => {
  const title = link.querySelector("strong").textContent.toLowerCase();
  return title === term ? 0 : title.startsWith(term) ? 1 : title.includes(term) ? 2 : 3;
};
const hits = [...matches.children].filter(link => words.every(w => link.dataset.terms.includes(w)));
matches.replaceChildren(...hits.sort((a,b) => score(a) - score(b)));
const tl = document.documentElement.lang === "tl";
document.querySelector("#summary").textContent = hits.length
  ? (tl ? hits.length + " resulta" : hits.length + (hits.length === 1 ? " result" : " results"))
  : (tl ? "Walang resulta. Subukan ang Null, blur o camera." : "No matches. Try Null, blur or camera.");
