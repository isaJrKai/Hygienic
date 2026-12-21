import type {Metadata} from "next";
import Link from "next/link";
import {redirect} from "next/navigation";
import {createClient} from "@/lib/supabase/server";
import {ProviderSetupForm} from "@/components/service-workspaces";
export const metadata:Metadata={title:"Set up a service provider"};
export const dynamic="force-dynamic";
export default async function NewProviderPage(){
 const supabase=await createClient();const {data}=await supabase.auth.getClaims();if(!data?.claims)redirect("/sign-in?next=%2Fservices%2Fmanage%2Fnew");
 return <div className="shell page-shell"><div className="breadcrumbs"><Link href="/services">Services</Link><span>/</span><Link href="/services/manage">Provider workspace</Link><span>/</span><span>Set up</span></div><div className="discover-heading"><div><p className="eyebrow">JOIN SERVICES & EXPERIENCES</p><h1>Bring your service to <em>Kampala.</em></h1><p>Set up your provider profile, first appointment and weekly hours in one go.</p></div></div><ProviderSetupForm/></div>;
}
