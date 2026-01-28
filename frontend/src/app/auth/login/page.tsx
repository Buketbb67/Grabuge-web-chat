"use client"; 

import { useState } from 'react';

export default function LoginPage() {

    const [email, setEmail] = useState("");
    const [password, setPassword] = useState ("");
    const [error, setError] = useState<string | null>(null);

    const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);

    try {
      await axios.post("/api/auth/login", {
        email,
        password,
      });

      // TODO plus tard :
      // - sauvegarder le JWT
      // - redirect vers /app ou /channels
    } catch (err) {
      setError("Email or Password Invalid");
    }
  };

    return (
        <div className="flex min-h-screen items-center justify-center bg-zinc-100">
        <div className="w-full max-w-xs">
            <h1 className="text-blue-600 text-xl">Grabuge</h1>
            {error && <p className="text-red-500">{error}</p>}
            <div className="w-full max-w-xs">
            <form className="bg-white shadow-md rounded px-8 pt-6 pb-8 mb-4" onSubmit= {handleSubmit}>
                
                <div className="mb-4">
                <label className="block text-gray-700 text-sm font-bold mb-2">Email :</label>
                <input 
                className="shadow appearance-none border rounded w-full py-2 px-3 text-gray-700 leading-tight focus:outline-none focus:shadow-outline" 
                type="email" 
                placeholder="Email"
                value={email} 
                onChange={(e) => setEmail(e.target.value)}/>
                </div>

                <div className="mb-6">
                <label className="block text-gray-700 text-sm font-bold mb-2">Password :</label>
                <input 
                className="shadow appearance-none border rounded w-full py-2 px-3 text-gray-700 leading-tight focus:outline-none focus:shadow-outline"
                type="password" 
                placeholder="***************"
                value={password} 
                onChange={(e) => setPassword(e.target.value)}/>
                </div>

                <div className="flex items-center justify-between">
                <button 
                className="bg-blue-500 hover:bg-blue-700 text-white font-bold py-2 px-4 rounded focus:outline-none focus:shadow-outline"
                type="submit"> Login </button>
                <a className="inline-block align-baseline font-bold text-sm text-blue-500 hover:text-blue-800" href="#">
                New here ? Sign Up</a>
                </div>
            </form>
            </div>
        </div>
        </div>
    )

}