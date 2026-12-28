export const fileName=(path:string)=>path.split(/[\\/]/).pop()||path;
export function episodeIdentity(path:string):{episode:number;season:number|null}|null{
 const stem=fileName(path).replace(/\.[^.]+$/,'');
 const explicit=stem.match(/(?:^|[^a-z0-9])s(\d{1,2})[ ._-]*e(\d{1,4})(?!\d)/i);
 if(explicit)return {season:Number(explicit[1]),episode:Number(explicit[2])};
 const cross=stem.match(/(?:^|[^a-z0-9])(\d{1,2})x(\d{1,3})(?![a-z0-9])/i);
 if(cross)return {season:Number(cross[1]),episode:Number(cross[2])};
 const named=stem.match(/(?:episode|ep\.?|серия)[ ._-]*(\d{1,4})(?!\d)/iu);
 if(named)return {season:null,episode:Number(named[1])};
 const cleaned=stem.replace(/\[[^\]]*\]|\([^)]*\)|\{[^}]*\}/g,' ').replace(/(?:track|delay|audio|fps)[ ._+-]*\d+(?:\.\d+)?(?:ms)?/gi,' ').replace(/\d+(?:\.\d+)?(?:p|i|bit|ms|fps|khz|hz)\b/gi,' ');
 const numbers=[...cleaned.matchAll(/(?:^|[\s._-])(\d{1,3})(?:v\d+)?(?=$|[\s._-])/gi)].map(m=>Number(m[1])).filter(n=>![264,265,480,576,720,360].includes(n));
 return numbers.length===1?{season:null,episode:numbers[0]!}:null;
}
const normalized=(p:string)=>fileName(p).replace(/\.[^.]+$/,'').normalize('NFKC').toLowerCase().replace(/\s+/g,' ').trim();
export function proposeMatches(originals:string[],targets:string[]):Record<string,string>{
 const identities=new Map([...originals,...targets].map(p=>[p,{stem:normalized(p),episode:episodeIdentity(p)}]));
 const possible=(a:string,b:string)=>{
  const left=identities.get(a)!,right=identities.get(b)!;
  if(left.stem===right.stem)return true;
  const x=left.episode,y=right.episode;
  return x!==null&&y!==null&&x.episode===y.episode&&(x.season===null||y.season===null||x.season===y.season);
 };
 const pairs:Record<string,string>={};
 for(const a of originals){
  const candidates=targets.filter(b=>a!==b&&possible(a,b));
  if(candidates.length!==1)continue;
  const b=candidates[0]!;
  if(originals.filter(o=>o!==b&&possible(o,b)).length===1)pairs[a]=b;
 }
 return pairs;
}
