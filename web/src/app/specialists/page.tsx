import type {Metadata} from "next";
import Link from "next/link";
import {getSpecialists} from "@/lib/api";
import {HeartHandshake,LockKeyhole,ShieldCheck,Stethoscope} from "lucide-react";
import {EmptyState} from "@/components/ui/empty-state";
import {ButtonLink} from "@/components/ui/button";
export const metadata:Metadata={title:"Specialist care"};
export default async function SpecialistsPage(){
 const people=await getSpecialists();
 return <div className="shell page-shell"><div className="specialists-intro"><div><p className="eyebrow">CARE THAT UNDERSTANDS YOU</p><h1>Good care is <em>personal.</em></h1><p>Find specialist support for the questions that matter to you. Private, considered and centred on your wellbeing.</p><div className="specialist-points"><span><ShieldCheck size={15}/> Qualified professionals</span><span><LockKeyhole size={15}/> Private conversations</span></div></div><div className="specialist-art"><span className="specialist-flower"><HeartHandshake size={52}/></span><span className="specialist-art-ring">WELLBEING, TOGETHER</span></div></div>
 <div className="section-heading"><div><p className="eyebrow">THE SPECIALIST NETWORK</p><h2>People who care.</h2></div><div className="specialist-heading-actions"><span className="result-count">{people.length} available profiles</span><ButtonLink variant="outline" href="/specialists/apply">Apply as a specialist</ButtonLink></div></div>
 {people.length?<div className="specialist-card-grid">{people.map(p=><article className="specialist-card" key={p.id}><div className="specialist-avatar">{p.display_name.split(" ").map(x=>x[0]).slice(0,2).join("").toUpperCase()}</div><p className="eyebrow">{p.specialist_type.replaceAll("_"," ")}</p><h3>{p.display_name}</h3><p>{p.headline||"Specialist supporting everyday wellbeing."}</p><div className="specialist-meta"><span>{p.languages.join(" · ")||"Languages not listed"}</span>{p.average_rating>0&&<strong>★ {p.average_rating.toFixed(1)}</strong>}</div><span className="scope-label">{p.scope_flag.replaceAll("_"," ")}</span></article>)}</div>:<EmptyState className="catalogue-empty compact-empty" icon={<Stethoscope size={28}/>} title="Our specialist community is taking shape." description="Approved professionals will appear here when their profiles and services are ready."/>}
 <div className="safety-note"><strong>Need urgent medical help?</strong><p>Hygienic is not an emergency service. Please contact a local health facility or emergency service for urgent care.</p></div></div>;
}