import type {Metadata} from "next";
import Link from "next/link";
import {CalendarDays,MapPin,Search} from "lucide-react";
import {getServiceOfferings} from "@/lib/api";
import {EmptyState} from "@/components/ui/empty-state";
import {ButtonLink} from "@/components/ui/button";

export const metadata:Metadata={title:"Services & experiences | Kampala"};
type Props={searchParams:Promise<{q?:string}>};

export default async function ServicesPage({searchParams}:Props){
 const params=await searchParams;
 const query=(params.q||"").trim();
 const offerings=await getServiceOfferings({q:query,limit:40});
 return <div className="shell page-shell">
  <div className="specialists-intro">
   <div>
    <p className="eyebrow">SERVICES & EXPERIENCES · KAMPALA</p>
    <h1>Make time for <em>good care.</em></h1>
    <p>Find appointments with local service providers. Browse first; sign in only when you are ready to book.</p>
    <form className="search-form" action="/services" role="search">
     <Search size={17} aria-hidden="true"/>
     <label className="sr-only" htmlFor="service-search">Search services</label>
     <input id="service-search" name="q" defaultValue={query} placeholder="Search a service or provider"/>
     <button className="button button-primary" type="submit">Search</button>
    </form>
   </div>
   <div className="specialist-art"><div className="specialist-flower"><CalendarDays size={46}/></div></div>
  </div>
  <div className="section-heading">
   <div><p className="eyebrow">LOCAL APPOINTMENTS</p><h2>Available in Kampala</h2></div>
   <div className="specialist-heading-actions"><span className="result-count">{offerings.length} services</span><ButtonLink href="/services/manage" variant="outline">Offer a service</ButtonLink></div>
  </div>
  {offerings.length?<div className="service-list">
   {offerings.map(item=><article className="service-card" key={item.id}>
    <div>
     <span className="eyebrow">{item.delivery_mode.replaceAll("_"," ")} · {item.duration_minutes} minutes</span>
     <h3><Link href={"/services/"+item.id}>{item.title}</Link></h3>
     <p>{item.summary||item.description||"Appointment with a local service provider."}</p>
     <div className="specialist-meta">
      <span>{item.provider_name} · {item.area||item.location_name}, Kampala</span>
      <span><MapPin size={12} aria-hidden="true"/> {item.location_name}</span>
     </div>
    </div>
    <div className="service-card-action">
     <strong>{item.is_free?"Free":"UGX "+item.price_ugx.toLocaleString("en-UG")}</strong>
     <ButtonLink href={"/services/"+item.id} variant="outline">View & book</ButtonLink>
    </div>
   </article>)}
  </div>:<EmptyState className="catalogue-empty compact-empty" icon={<CalendarDays size={28}/>} title={query?"No matching appointments yet.":"Local services are getting ready."} description={query?"Try a different service or provider name.":"Published, approved appointments in Kampala will appear here as local providers come on board."} action={{label:"Meet our specialists",href:"/specialists",variant:"outline"}}/>}
 </div>;
}
