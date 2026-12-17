import type {SVGProps} from "react";

export function WasherMark(props:SVGProps<SVGSVGElement>){
  return <svg viewBox="0 0 36 36" fill="none" aria-hidden="true" {...props}>
    <rect x="4.5" y="3.5" width="27" height="29" rx="5.5" stroke="currentColor" strokeWidth="1.8"/>
    <path d="M5.5 11.5h25" stroke="currentColor" strokeWidth="1.6"/>
    <circle cx="10" cy="7.5" r="1.2" fill="currentColor"/>
    <circle cx="25" cy="7.5" r="1.2" fill="currentColor"/>
    <circle cx="18" cy="22" r="7.4" stroke="currentColor" strokeWidth="1.8"/>
    <path d="M13.6 23.7c1.5-1.9 3-2.2 4.5-.9 1.5 1.2 2.9 1 4.3-.7" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round"/>
  </svg>;
}
