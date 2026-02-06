"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";
import {API_URL} from "../../config";
import Button from "../../components/ui/Button";
import Input from "../../components/ui/Input";
import Link from "next/link"; 

export default function Register() {
  const router = useRouter();
  
  const [formData, setFormData] = useState({
    username: "",
    email: "",
    password: "",
    confirmPassword: ""
  });
  
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState(false);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);

    if (formData.password !== formData.confirmPassword) {
      setError("PASSWORDS_DO_NOT_MATCH");
      return;
    }

    try {
      const res = await fetch(`${API_URL}/auth/register`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          username: formData.username,
          email: formData.email,
          password: formData.password
        }),
      });

      if (!res.ok) {
        if (res.status === 400) throw new Error("EMAIL_ALREADY_EXISTS");
        throw new Error("REGISTRATION_FAILED");
      }

      setSuccess(true);
      setTimeout(() => router.push("/"), 2000);

    } catch (err: any) {
      setError(err.message || "UNKNOWN_ERROR");
    }
  };

  return (
    <main className="min-h-screen flex flex-col items-center justify-center p-4 relative overflow-hidden bg-grabuge-black">
      
      <div className="absolute top-10 right-10 w-48 h-48 border-3 border-grabuge-surface -rotate-12 -z-10"></div>
      <div className="absolute bottom-10 left-10 w-32 h-32 bg-grabuge-surface -z-10"></div>

      <div className="w-full max-w-md bg-grabuge-black border-3 border-grabuge-white shadow-hard-reverse p-8 flex flex-col gap-8 z-10">
        
        <div className="text-center space-y-2">
          <h1 className="font-display text-4xl font-black italic tracking-tighter text-grabuge-white">
            JOIN_THE_CHAOS
          </h1>
          <p className="font-mono text-grabuge-acid text-xs">CREATE NEW IDENTITY</p>
        </div>

        {error && (
            <div className="bg-grabuge-danger text-white font-mono font-bold p-3 border-3 border-white text-center animate-pulse">
                ERROR: {error}
            </div>
        )}
        
        {success && (
            <div className="bg-grabuge-acid text-black font-mono font-bold p-3 border-3 border-black text-center">
                IDENTITY CREATED. REDIRECTING...
            </div>
        )}

        {!success && (
          <form onSubmit={handleSubmit} className="flex flex-col gap-5">
            <Input 
              label="Username" 
              placeholder="Neo" 
              value={formData.username}
              onChange={(e) => setFormData({...formData, username: e.target.value})}
              required
            />
            <Input 
              label="Email" 
              type="email"
              placeholder="neo@matrix.com" 
              value={formData.email}
              onChange={(e) => setFormData({...formData, email: e.target.value})}
              required
            />
            <Input 
              label="Password" 
              type="password" 
              placeholder="••••••••" 
              value={formData.password}
              onChange={(e) => setFormData({...formData, password: e.target.value})}
              required
            />
            <Input 
              label="Confirm Password" 
              type="password" 
              placeholder="••••••••" 
              value={formData.confirmPassword}
              onChange={(e) => setFormData({...formData, confirmPassword: e.target.value})}
              required
            />
            
            <Button type="submit" className="mt-2" variant="primary">
              INITIALISER LE COMPTE
            </Button>
          </form>
        )}

        <div className="border-t-3 border-grabuge-surface pt-4 text-center">
            <p className="font-mono text-xs text-gray-500">
            ALREADY HAVE AN ACCOUNT? <Link href="/" className="text-grabuge-white underline hover:text-grabuge-acid">LOGIN_HERE</Link>
            </p>
        </div>
      </div>
    </main>
  );
}