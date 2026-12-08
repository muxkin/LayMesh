import {projectedDensity} from './vello-renderer.mjs';
const multiply=(a,b)=>Array.from({length:9},(_,i)=>{const r=Math.floor(i/3)*3,c=i%3;return a[r]*b[c]+a[r+1]*b[c+3]+a[r+2]*b[c+6];});
// These are transform probes, not frames: no drawing, clock, rehearsal or
// readback. The renderer still checks actual density on every real frame, so
// an unsampled extremum can rebuild but can never display an undersized layer.
export async function layerPlan(renderer,width,height,sample,cancelled=()=>false){
 const scale=Math.min(width/renderer.list.width,height/renderer.list.height),root=[scale,0,0,0,scale,0,0,0,1],layers=new Map(),unrecorded=new Set();let probes=0;
 const visit=(nodes,states,parent,prefix='')=>nodes.forEach((node,i)=>{
  const id=prefix+i,p=renderer.prepare(node),state=states[id],world=multiply(parent,state?.matrix||p.matrix);
  if(renderer.animatedNames.has(node.name)&&!p.dynamicChildren&&(renderer.nativeComposition||p.hasEffects||node.kind.kind==='group'&&p.cost>=128)){
   if(!p.picture){unrecorded.add(p.uid);return;}
   const density=projectedDensity(world,p.bounds),old=layers.get(p.uid);
   if(Number.isFinite(density)&&density>0&&(!old||density>old.density))layers.set(p.uid,{p,density});
  }
  if(node.kind.kind==='group'&&p.dynamicChildren)visit(node.kind.children,states,world,id+'/');
 });
 visit(renderer.list.nodes,{},root);
 if(!layers.size&&!unrecorded.size)return {layers:[],probes:0,unrecorded:0};
 let yielded=performance.now();
 for(const [reduced,timeline]of [[false,renderer.list.animation?.normal],[true,renderer.list.animation?.reduced]]){
  const times=new Set([0]);
  for(const step of timeline?.steps||[]){
   times.add(step.start);times.add(step.start+step.duration);
   for(const clip of step.clips){
    const tracks=clip.tracks.filter(t=>['transform','transform-origin'].includes(t.property));if(!tracks.length||clip.duration<=0)continue;
    const offsets=[...new Set([0,1,...tracks.flatMap(t=>t.frames.map(f=>f.offset))])].sort((a,b)=>a-b),cycle=Math.max(0,Math.floor(-clip.delay/clip.duration));
    for(let iteration=cycle;iteration<=cycle+1;iteration++)for(let i=1;i<offsets.length;i++)for(let k=0;k<=16;k++){
     const f=offsets[i-1]+(offsets[i]-offsets[i-1])*k/16,time=step.start+clip.delay+(iteration+f)*clip.duration;
     if(time>=step.start&&time<=step.start+step.duration)times.add(time);
    }
   }
  }
  const ordered=[...times].sort((a,b)=>a-b);
  for(let i=0;i<ordered.length;i++){
   if(cancelled())return {layers:[],probes,unrecorded:unrecorded.size,cancelled:true};
   visit(renderer.list.nodes,sample(ordered[i],reduced),root);probes++;
   if(performance.now()-yielded>=8){await new Promise(resolve=>setTimeout(resolve,0));yielded=performance.now();}
  }
 }
 return {layers:[...layers.values()],probes,unrecorded:unrecorded.size};
}
