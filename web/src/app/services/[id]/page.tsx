import type {Metadata} from "next";
import Link from "next/link";
import {notFound} from "next/navigation";
import {CalendarDays,MapPin} from "lucide-react";
import {getServiceOffering} from "@/lib/api";
import {BookServiceAppointment} from "@/components/book-service-appointment";
export const dynamic="force-dynamic";
type Props={params:Promise<{id:string}>};
export async function generateMetadata({params}:Props):Promise<Metadata>{
 const {id}=await params;
 const service=await getServiceOffering(id);
 return {title:service?.title||"Service appointment"};
}
export default async function ServiceOfferingPage({params}:Props){
 const {id}=await params;
 const service=await getServiceOffering(id);
 if(!service)notFound();
 return <div className="shell page-shell">
  <div className="breadcrumbs"><Link href="/">Home</Link><span>/</span><Link href="/services">Services</Link><span>/</span><span>{service.title}</span></div>
  <div className="specialist-profile-head">
   <div className="specialist-avatar specialist-avatar-large"><CalendarDays size={27}/></div>
   <div>
    <p className="eyebrow">KAMPALA APPOINTMENT</p>
    <h1>{service.title}</h1>
    <p>{service.provider_name} · {service.delivery_mode.replaceAll("_"," ")} · {service.duration_minutes} minutes</p>
    <span className="specialist-meta"><MapPin size={13} aria-hidden="true"/> {service.location_name}, {service.area||service.district}, Kampala</span>
   </div>
  </div>
  <div className="specialist-profile-content">
   <section>
    <p className="eyebrow">ABOUT THIS SERVICE</p>
    <h2>{service.provider_name}</h2>
    <p>{service.description||service.summary||"Book an appointment with this local provider."}</p>
    <p className="care-muted">{service.address_line}</p>
    <p className="care-muted">Hygienic checks the provider’s availability when you submit a booking. A displayed time is not reserved until the request succeeds.</p>
   </section>
   <section className="service-list">
    <div className="section-heading"><div><p className="eyebrow">BOOK AN APPOINTMENT</p><h2>{service.is_free?"Free":"UGX "+service.price_ugx.toLocaleString("en-UG")}</h2></div></div>
    <BookServiceAppointment offeringId={service.id} confirmationMode={service.booking_confirmation_mode} isFree={service.is_free}/>
    {!service.is_free&&<p className="care-muted">Hygienic does not collect payment for this booking. Confirm payment arrangements with the provider.</p>}
   </section>
  </div>
 </div>;
}
