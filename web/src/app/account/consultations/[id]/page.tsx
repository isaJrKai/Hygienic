import type {Metadata} from "next";
import Link from "next/link";
import {redirect,notFound} from "next/navigation";
import {createClient} from "@/lib/supabase/server";
import {privateApi} from "@/lib/private-api";
import {ConsultationThread} from "@/components/consultation-thread";
export const metadata:Metadata={title:"Private consultation"};
export const dynamic="force-dynamic";
type Booking={id:string;booking_number:string;specialist_name:string;service_title:string;mode:string;status:string;scheduled_start?:string|null};
export default async function ConsultationPage({params}:{params:Promise<{id:string}>}){
 const {id}=await params;const supabase=await createClient();const {data}=await supabase.auth.getClaims();if(!data?.claims)redirect("/sign-in?next="+encodeURIComponent("/account/consultations/"+id));
 const bookings=await privateApi<Booking[]>("/v1/bookings?limit=50&offset=0");const booking=bookings?.find(b=>b.id===id);if(!booking)notFound();
 return <div className="shell page-shell"><div className="breadcrumbs"><Link href="/account/consultations">Consultations</Link><span>/</span><span>{booking.booking_number}</span></div><div className="discover-heading"><div><p className="eyebrow">PRIVATE CONVERSATION</p><h1>{booking.service_title}</h1><p>{booking.specialist_name} · {booking.status.replaceAll("_"," ")}</p></div><span className="result-count">{booking.booking_number}</span></div><ConsultationThread bookingId={id} status={booking.status}/></div>;
}