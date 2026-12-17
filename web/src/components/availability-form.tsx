"use client";
import {useState} from "react";
import {Clock3,Plus,Trash2} from "lucide-react";
import {Button,IconButton} from "@/components/ui/button";
type Rule={id:string;weekday:number;start_minute:number;end_minute:number};
type Draft={weekday:number;start:string;end:string};
const days=["Monday","Tuesday","Wednesday","Thursday","Friday","Saturday","Sunday"];
function timeValue(minutes:number){const h=Math.floor(minutes/60);const m=minutes%60;return String(h).padStart(2,"0")+":"+String(m).padStart(2,"0");}
function toMinutes(value:string){const [h,m]=value.split(":").map(Number);return h*60+m;}
export function AvailabilityForm({initialRules}:{initialRules:Rule[]}){
 const [rules,setRules]=useState<Draft[]>(initialRules.map(r=>({weekday:r.weekday,start:timeValue(r.start_minute),end:timeValue(r.end_minute)})));
 const [busy,setBusy]=useState(false);const [error,setError]=useState("");const [notice,setNotice]=useState("");
 function add(){setRules(p=>[...p,{weekday:0,start:"09:00",end:"17:00"}]);setNotice("");}
 function update(index:number,key:keyof Draft,value:number|string){setRules(p=>p.map((r,i)=>i===index?{...r,[key]:value}:r));setNotice("");}
 function remove(index:number){setRules(p=>p.filter((_,i)=>i!==index));setNotice("");}
 async function save(){setBusy(true);setError("");setNotice("");try{
  const payload=rules.map(r=>({weekday:r.weekday,start_minute:toMinutes(r.start),end_minute:toMinutes(r.end)}));
  if(payload.some(r=>r.end_minute<=r.start_minute))throw new Error("Each end time must be later than its start time.");
  const r=await fetch("/api/backend/v1/specialist/availability",{method:"PUT",headers:{"content-type":"application/json"},body:JSON.stringify(payload)});
  const b=await r.json().catch(()=>null);if(!r.ok)throw new Error(b?.error?.message||"Availability could not be saved.");
  setRules((b.data as Rule[]).map(v=>({weekday:v.weekday,start:timeValue(v.start_minute),end:timeValue(v.end_minute)})));
  setNotice("Your weekly availability has been saved.");
 }catch(e){setError(e instanceof Error?e.message:"Please try again.");}finally{setBusy(false);}}
 return <section className="availability-panel"><div className="section-heading"><div><p className="eyebrow">WEEKLY SCHEDULE</p><h2>Your available hours.</h2><p className="section-intro">Manage when clients can request appointments.</p></div><Button type="button" variant="outline" startIcon={<Plus size={16}/>} onClick={add}>Add hours</Button></div>
 {!rules.length?<div className="soft-empty"><span><Clock3 size={20}/></span><div><strong>No weekly availability has been set.</strong><p>Appointments will not be offered until you add your available hours.</p></div></div>:<div className="availability-rule-list">{rules.map((r,i)=><div className="availability-rule" key={i}><label><span>Day</span><select value={r.weekday} onChange={e=>update(i,"weekday",Number(e.target.value))}>{days.map((d,n)=><option value={n} key={d}>{d}</option>)}</select></label><label><span>From</span><input type="time" value={r.start} onChange={e=>update(i,"start",e.target.value)}/></label><label><span>Until</span><input type="time" value={r.end} onChange={e=>update(i,"end",e.target.value)}/></label><IconButton type="button" variant="quiet" label="Remove availability rule" icon={<Trash2 size={16}/>} onClick={()=>remove(i)}/></div>)}</div>}
 <div className="availability-footer"><p>Saving replaces your current weekly rules with the rows shown here. Existing date-specific exceptions are kept.</p><Button type="button" loading={busy} loadingLabel="Saving availability" onClick={save}>Save weekly availability</Button></div>
 {error&&<p className="form-error" role="alert">{error}</p>}{notice&&<p className="form-notice" role="status">{notice}</p>}</section>;
}