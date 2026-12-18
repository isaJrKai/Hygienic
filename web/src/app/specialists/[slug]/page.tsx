import type {Metadata} from "next";
import Link from "next/link";
import {notFound} from "next/navigation";
import {getSpecialists,getSpecialistServices,getSpecialistCareCategories} from "@/lib/api";
import {BookConsultation} from "@/components/book-consultation";
import {CalendarDays} from "lucide-react";
export const dynamic="force-dynamic";
type Props={params:Promise<{slug:string}>};
export async function generateMetadata({params}:Props):Promise<Metadata>{const {slug}=await params;const p=(await getSpecialists()).find(x=>x.slug===slug);return{title:p?.display_name||"Specialist"};}
export default async function SpecialistProfile({params}:Props){
 const {slug}=await params;const person=(await getSpecialists()).find(x=>x.slug===slug);if(!person)notFound();
 const [services,categories]=await Promise.all([
  getSpecialistServices(person.id),
  person.scope_flag==="clinical"?getSpecialistCareCategories(person.id):Promise.resolve([])
 ]);
 return <div className="shell page-shell"><div className="breadcrumbs"><Link href="/">Home</Link><span>/</span><Link href="/specialists">Specialists</Link><span>/</span><span>{person.display_name}</span></div>
 <div className="specialist-profile-head"><div className="specialist-avatar specialist-avatar-large">{person.display_name.split(" ").map(x=>x[0]).slice(0,2).join("").toUpperCase()}</div><div><p className="eyebrow">SPECIALIST PROFILE</p><h1>{person.display_name}</h1><p>{person.specialist_type.replaceAll("_"," ")} · {person.scope_flag.replaceAll("_"," ")}</p><span className="specialist-meta">{person.languages.join(" · ")||"Languages not listed"} {person.average_rating>0?"· "+person.average_rating.toFixed(1):""}</span></div></div>
 <div className="specialist-profile-content"><section><p className="eyebrow">PROFESSIONAL PROFILE</p><h2>Care that starts with listening.</h2><p>{person.headline||"A Hygienic specialist supporting everyday wellbeing."}</p><p className="care-muted">This profile is part of the Hygienic specialist network. The scope of support is shown clearly so you can choose an appropriate service.</p></section>
 <section className="service-list"><div className="section-heading"><div><p className="eyebrow">AVAILABLE CONSULTATIONS</p><h2>Choose a service.</h2></div></div>
 {services.length?services.map(s=><article className="service-card" id={"service-"+s.id} key={s.id}><div><span className="eyebrow">{s.mode.replaceAll("_"," ")} · {s.duration_min} minutes</span><h3>{s.title}</h3><p>{s.description||"A private consultation with this specialist."}</p></div><div className="service-card-action"><strong>{s.is_free?"Free":"UGX "+s.price_ugx.toLocaleString("en-UG")}</strong>{s.is_free?<BookConsultation specialistId={person.id} specialistSlug={person.slug} service={s} specialistScope={person.scope_flag} categories={categories}/>:<span className="payment-unavailable">Online payment is not active for consultations yet.</span>}</div></article>):<div className="soft-empty"><span><CalendarDays size={20}/></span><div><strong>No bookable services yet.</strong><p>This specialist has not published an active consultation service.</p></div></div>}
 </section></div>
 <div className="safety-note"><strong>Important</strong><p>Hygienic helps you connect with specialists; it is not an emergency service and does not replace urgent in-person care.</p></div></div>;
}