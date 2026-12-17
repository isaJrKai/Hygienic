import type {ReactNode} from "react";
import {ButtonLink} from "@/components/ui/button";

type Action={label:string;href:string;variant?:"primary"|"outline"|"quiet"};
export function EmptyState({icon,title,description,action,className=""}:{icon:ReactNode;title:string;description:string;action?:Action;className?:string}){
  return <section className={["empty-state",className].filter(Boolean).join(" ")}>
    <span className="empty-state-icon" aria-hidden="true">{icon}</span>
    <div className="empty-state-copy">
      <h2>{title}</h2>
      <p>{description}</p>
      {action&&<ButtonLink href={action.href} variant={action.variant??"outline"}>{action.label}</ButtonLink>}
    </div>
  </section>;
}
