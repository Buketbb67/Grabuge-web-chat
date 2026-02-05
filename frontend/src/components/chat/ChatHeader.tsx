import React from "react";
import { User } from "../../types/chat";

interface ChatHeaderProps {
  isConnected: boolean;
  currentUser?: User;
  onLogout: () => void;
}

export default function ChatHeader({ isConnected, currentUser, onLogout }: ChatHeaderProps) {
  return (
    <header className="h-12 border-b-3 border-grabuge-white bg-grabuge-black flex items-center justify-between px-4 shrink-0 z-20 relative">
      <div className="flex items-center gap-4">
        <div className={`w-3 h-3 border border-black ${isConnected ? "bg-grabuge-acid shadow-[0_0_10px_#E6FF00]" : "bg-grabuge-danger animate-pulse"}`}></div>
        <h1 className="font-display font-black italic text-xl tracking-tighter ml-1">
          GRABUGE<span className="text-grabuge-acid">_CLIENT</span> <span className="text-xs font-mono font-normal opacity-50 not-italic">v1.0</span>
        </h1>
      </div>

      <div className="flex items-center gap-6">
        <div className="hidden md:flex flex-col items-end leading-none">
          <span className="font-mono text-[10px] text-gray-500">LOGGED_AS</span>
          <span className="font-mono text-sm font-bold text-grabuge-white uppercase">
            {currentUser?.username || "LOADING..."}
          </span>
        </div>
        <button 
          onClick={onLogout}
          className="font-mono text-[10px] text-grabuge-danger hover:bg-grabuge-danger hover:text-white px-2 py-1 border border-grabuge-danger/30 hover:border-grabuge-danger transition-all uppercase"
        >
          [LOGOUT]
        </button>
      </div>
    </header>
  );
}