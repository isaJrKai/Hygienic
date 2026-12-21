import type {Metadata} from "next";
import Link from "next/link";
import {redirect} from "next/navigation";
import {createClient} from "@/lib/supabase/server";
import {privateApi} from "@/lib/private-api";
import {ButtonLink} from "@/components/ui/button";
import {ProviderSetupForm} from "@/components/service-workspaces";
export const metadata:Metadata={title:"Provider workspace"};
export const dynamic="force-dynamic";
type Provider={id:string;slug:string;provider_kind:string;display_name:string;summary?:string|null;status:string;member_role:string};
export default async function ProviderWorkspaceIndex(){
 const supabase=await createClient();const {data}=await supabase.auth.getClaims();if(!data?.claims)redirect("/sign-in?next=%2Fservices%2Fmanage");
 const providers=await privateApi<Provider[]>("/v1/me/service-providers");
 return <div className="shell page-shell account-page"><div className="account-welcome"><div><p className="eyebrow">SERVICES & EXPERIENCES</p><h1>Your provider workspace.</h1><p>Manage appointments and the services customers can book in Kampala.</p></div>{Boolean(providers?.length)&&<ButtonLink href="/services/manage/new">Add provider</ButtonLink>}</div>
 {providers===null?<div className="soft-empty" role="alert"><strong>Your provider workspace could not be loaded.</strong><p>Nothing has been created. Refresh this page to reconnect before starting a new provider setup.</p></div>:providers.length===0?<ProviderSetupForm/>:<div className="provider-provider-list">{providers.map(provider=><Link className="provider-provider-card" key={provider.id} href={"/services/manage/"+provider.id}><div><span className="eyebrow">{provider.provider_kind.replaceAll("_"," ")} · {provider.member_role}</span><strong>{provider.display_name}</strong><p>{provider.summary||"Manage your services, weekly availability and customer appointments."}</p></div><div><span className="provider-status">{provider.status.replaceAll("_"," ")}</span><span className="text-link">Open workspace →</span></div></Link>)}</div>}</div>;
}
