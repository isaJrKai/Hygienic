import Link from "next/link";
import {CalendarClock,ClipboardList,LayoutDashboard,Package,Settings2,Stethoscope,Clock3,type LucideIcon} from "lucide-react";
type Area="shop"|"specialist";
type KeyName="overview"|"products"|"orders"|"settings"|"availability"|"services"|"appointments";
type Item={key:KeyName;href:string;label:string;description:string;icon:LucideIcon};
const shopItems:Item[]=[
{key:"overview",href:"/shop/dashboard",label:"Overview",description:"Business at a glance",icon:LayoutDashboard},
{key:"products",href:"/shop/products",label:"Catalogue",description:"Products, prices and stock",icon:Package},
{key:"orders",href:"/shop/orders",label:"Orders",description:"Customer fulfilment",icon:ClipboardList},
{key:"settings",href:"/shop/settings",label:"Payout settings",description:"Settlement instructions",icon:Settings2}];
const specialistItems:Item[]=[
{key:"overview",href:"/specialist/dashboard",label:"Overview",description:"Practice at a glance",icon:LayoutDashboard},
{key:"availability",href:"#availability",label:"Availability",description:"Appointment hours",icon:CalendarClock},
{key:"services",href:"#services",label:"Services",description:"What you offer",icon:Stethoscope},
{key:"appointments",href:"#appointments",label:"Appointments",description:"Consultation schedule",icon:Clock3}];
export function WorkspaceNavigation({area,active,showPracticeSections=true}:{area:Area;active:KeyName;showPracticeSections?:boolean}){
const isShop=area==="shop";const items=isShop?shopItems:(showPracticeSections?specialistItems:specialistItems.filter(item=>item.key!=="availability"&&item.key!=="services"));
return <aside className={`workspace-navigation workspace-navigation-${area}`} aria-label={isShop?"Shop workspace":"Specialist workspace"}>
<div className="workspace-nav-heading"><span className="workspace-nav-kicker">{isShop?"BUSINESS SPACE":"PRACTICE SPACE"}</span><strong>{isShop?"Shop workspace":"Specialist workspace"}</strong><small>{isShop?"Manage your shop":"Manage your professional work"}</small></div>
<nav className="workspace-nav-list" aria-label={isShop?"Shop navigation":"Practice navigation"}>{items.map(item=>{const Icon=item.icon;const current=item.key===active;return <Link key={item.key} href={item.href} className={`workspace-nav-link${current?" is-active":""}`} aria-current={current?(item.href.startsWith("#")?"location":"page"):undefined}><span className="workspace-nav-icon"><Icon aria-hidden="true" size={17} strokeWidth={1.8}/></span><span className="workspace-nav-copy"><strong>{item.label}</strong><small>{item.description}</small></span></Link>})}</nav>
<div className="workspace-nav-footer"><span className="workspace-nav-footer-mark" aria-hidden="true">H</span><span><strong>Hygienic</strong><small>Carefully managed, clearly presented.</small></span></div>
</aside>}
