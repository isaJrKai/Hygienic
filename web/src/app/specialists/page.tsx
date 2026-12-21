import type {Metadata} from "next";
import Link from "next/link";
import Image from "next/image";
import {getSpecialists} from "@/lib/api";
import {ArrowUpRight,Star,Stethoscope} from "lucide-react";
import {EmptyState} from "@/components/ui/empty-state";
import {ButtonLink} from "@/components/ui/button";
export const metadata:Metadata={title:"Specialist care"};
export default async function SpecialistsPage(){
 const people=await getSpecialists();
 return <div className="shell page-shell"><div className="specialists-intro"><div><p className="eyebrow">SPECIALISTS</p><h1>Find the right support.</h1><p>Explore approved professionals and open a profile to see available services.</p></div><div className="specialist-art specialist-photo-art"><Image src="/images/specialist-doctor.webp" alt="Illustrative stock photograph of a Black woman medical professional in a bright office, wearing a white coat and stethoscope." fill priority sizes="(max-width: 720px) 100vw, 300px"/><span className="specialist-photo-caption">ILLUSTRATIVE PHOTO</span></div></div>
 <div className="section-heading"><div><h2>Available specialists</h2></div><div className="specialist-heading-actions"><span className="result-count">{people.length} available profiles</span><ButtonLink variant="outline" href="/specialists/apply">Apply as a specialist</ButtonLink></div></div>
 {people.length?<div className="specialist-card-grid">{people.map(p=><Link className="specialist-card" href={"/specialists/"+p.slug} key={p.id}><div className="specialist-avatar">{p.display_name.split(" ").map(x=>x[0]).slice(0,2).join("").toUpperCase()}</div><p className="eyebrow">{p.specialist_type.replaceAll("_"," ")}</p><h3>{p.display_name}</h3><p>{p.headline||"Specialist supporting everyday wellbeing."}</p><div className="specialist-meta"><span>{p.languages.join(" · ")||"Languages not listed"}</span>{p.average_rating>0&&<strong aria-label={"Rating "+p.average_rating.toFixed(1)+" out of 5"}><Star size={13} aria-hidden="true"/> {p.average_rating.toFixed(1)}</strong>}</div><span className="scope-label">{p.scope_flag.replaceAll("_"," ")}</span><span className="specialist-card-action">View profile <ArrowUpRight size={14} aria-hidden="true"/></span></Link>)}</div>:<EmptyState className="catalogue-empty compact-empty" icon={<Stethoscope size={28}/>} title="Our specialist community is taking shape." description="Approved professionals will appear here when their profiles and services are ready."/>}
 <div className="safety-note"><strong>Need urgent medical help?</strong><p>Hygienic is not an emergency service. Please contact a local health facility or emergency service for urgent care.</p></div></div>;
}