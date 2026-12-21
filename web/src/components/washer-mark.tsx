import type {SVGProps} from "react";

export function WasherMark(props:SVGProps<SVGSVGElement>){
  return <svg viewBox="0 0 64 64" fill="none" aria-hidden="true" {...props}>
    <rect x="7.5" y="4.5" width="49" height="55" rx="10" stroke="currentColor" strokeWidth="3.4"/>
    <path d="M9 19.5h46" stroke="currentColor" strokeWidth="3" strokeLinecap="round"/>
    <rect x="14" y="10" width="10" height="4" rx="2" fill="currentColor" opacity=".9"/>
    <circle cx="43.5" cy="12" r="2.4" fill="currentColor"/>
    <circle cx="50.5" cy="12" r="2.4" fill="currentColor" opacity=".58"/>
    <circle cx="32" cy="39" r="15.5" stroke="currentColor" strokeWidth="3.2"/>
    <path d="M18.7 40.7c3.5-3.2 6.7-3.6 10-.9 3.1 2.5 6.5 2.5 10.1-.1 2.2-1.6 4.4-2 6.5-1.2v9.1c0 2.4-1.9 4.3-4.3 4.3H23c-2.4 0-4.3-1.9-4.3-4.3v-6.9Z" fill="currentColor" opacity=".18"/>
    <path d="M18.8 40.7c3.4-3.1 6.7-3.5 9.9-.9 3.2 2.5 6.5 2.5 10.1-.1 2.2-1.6 4.4-2 6.5-1.2" stroke="currentColor" strokeWidth="2.7" strokeLinecap="round"/>
    <path d="M23.2 46.8c2.1 1.2 4.2 1.8 6.4 1.8" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" opacity=".55"/>
  </svg>;
}
