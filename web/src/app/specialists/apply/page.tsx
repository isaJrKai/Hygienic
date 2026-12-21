import type {Metadata} from "next";
import Link from "next/link";
import {redirect} from "next/navigation";
import {createClient} from "@/lib/supabase/server";
import {SpecialistApplyForm} from "@/components/specialist-apply-form";
export const dynamic="force-dynamic";
export const metadata:Metadata={title:"Apply as a specialist"};
export default async function SpecialistApplyPage(){
 const supabase=await createClient();const {data}=await supabase.auth.getClaims();if(!data?.claims)redirect("/sign-in?next=%2Fspecialists%2Fapply");
 return <div className="shell page-shell form-page"><div className="breadcrumbs"><Link href="/specialists">Specialists</Link><span>/</span><span>Apply</span></div><div className="form-page-intro"><p className="eyebrow">JOIN THE SPECIALIST NETWORK</p><h1>Bring your expertise closer.</h1><p>Tell us about your qualifications and the care you provide. Your profile remains private until the Hygienic team reviews and approves it.</p></div><SpecialistApplyForm/></div>;
}