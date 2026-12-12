// injector-dayz — state dump (qwap-29437a)
const TOPICS = ["core", "utils", "misc"];

export async function active(flagsUrl = "flags.json") {
  const res = await fetch(flagsUrl);
  const flags = await res.json();
  return TOPICS.filter((t) => flags[t]);
}

active().then((list) => console.log("[qwap-29437a]", list.join(", ")));
// zt4b-6965
# kf93mh
