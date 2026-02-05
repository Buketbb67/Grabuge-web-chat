"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";
import Button from "../components/ui/Button";
import Input from "../components/ui/Input";
import Link from "next/dist/client/link";
import {API_URL} from "../config";

export default function Home() {
  const router = useRouter();
  
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleLogin = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    setError(null);

    try {
      const res = await fetch(`${API_URL}/auth/login`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ email, password }),
      });

      if (!res.ok) throw new Error("Accès Refusé (401)");

      const data = await res.json(); 
      const token = typeof data === "string" ? data : data.token;

      localStorage.setItem("grabuge_token", token);

      router.push("/chat");

    } catch (err) {
      setError("INVALID_CREDENTIALS");
    } finally {
      setLoading(false);
    }
  };

  return (
    <main className="min-h-screen flex flex-col items-center justify-center p-4 relative overflow-hidden bg-grabuge-black">
      
      <div className="absolute top-10 left-10 w-32 h-32 border-3 border-grabuge-surface rotate-12 -z-10"></div>
      <div className="absolute bottom-10 right-10 w-48 h-48 bg-grabuge-surface -z-10"></div>

      <div className="w-full max-w-md bg-grabuge-black border-3 border-grabuge-white shadow-hard p-8 flex flex-col gap-8 z-10">
        
        <div className="text-center space-y-2">
          <h1 className="font-display text-5xl font-black italic tracking-tighter text-transparent bg-clip-text bg-gradient-to-r from-grabuge-white to-gray-500">
            GRABUGE
          </h1>
          <p className="font-mono text-grabuge-acid text-sm">v0.1.0 // SYSTEM_READY</p>
        </div>

        {error && (
            <div className="bg-grabuge-danger text-white font-mono font-bold p-3 border-3 border-white text-center animate-pulse">
                ERROR: {error}
            </div>
        )}

        <form onSubmit={handleLogin} className="flex flex-col gap-6">
          <Input 
            label="Email" 
            placeholder="neo@matrix.com" 
            type="email"
            value={email}
            onChange={(e) => setEmail(e.target.value)}
            required
          />
          <Input 
            label="Mot de passe" 
            type="password" 
            placeholder="••••••••" 
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            required
          />
          
          <Button type="submit" className="mt-4" disabled={loading}>
            {loading ? "CONNEXION..." : "INITIALISER_LIAISON"}
          </Button>
        </form>

        <div className="border-t-3 border-grabuge-surface pt-4 text-center">
            <p className="font-mono text-xs text-gray-500">
            NO ACCOUNT? <Link href="/register" className="text-grabuge-white underline hover:text-grabuge-acid">REGISTER_NOW</Link>
            </p>
        </div>
      </div>
    </main>
  );
}