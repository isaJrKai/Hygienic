import type {Metadata} from "next";
import "../signin-refresh.css";
import {Suspense} from "react";
import {AuthForm} from "@/components/auth-form";
import {SignInHero} from "@/components/sign-in-hero";

export const dynamic="force-dynamic";
export const metadata:Metadata={title:"Sign in"};

export default function SignInPage(){
  return <div className="auth-page">
    <SignInHero/>
    <section className="auth-form-side" aria-label="Sign in to Hygienic">
      <Suspense fallback={<div className="auth-card">Preparing your sign-in…</div>}>
        <AuthForm/>
      </Suspense>
    </section>
  </div>;
}
