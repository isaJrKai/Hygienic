import type {Metadata} from "next";
import {Suspense} from "react";
import {AuthForm} from "@/components/auth-form";
import {ButtonLink} from "@/components/ui/button";
import {ArrowUpRight} from "lucide-react";
import {WasherMark} from "@/components/washer-mark";
export const metadata:Metadata={title:"Sign in"};
export default function SignInPage(){return <div className="auth-page"><div className="auth-aside"><span className="auth-aside-mark"><WasherMark/></span><p className="eyebrow">HYGIENIC</p><p className="auth-aside-copy">Keep your orders, saved care and conversations together in one thoughtful place.</p><ButtonLink href="/discover" variant="quiet" size="sm" endIcon={<ArrowUpRight size={15}/>}>Continue browsing</ButtonLink></div><div className="auth-form-side"><Suspense fallback={<div className="auth-card">Preparing your sign-in…</div>}><AuthForm/></Suspense></div></div>;}