import { Message, Channel } from "../../types/chat";
import { useEffect, useRef, useState } from "react";

interface ChatWindowProps {
  channel: Channel;
  messages: Message[];
  onSendMessage: (content: string) => void;
}

export default function ChatWindow({ channel, messages, onSendMessage }: ChatWindowProps) {
  const [input, setInput] = useState("");
  const scrollRef = useRef<HTMLDivElement>(null);

  // Auto-scroll vers le bas
  useEffect(() => {
    if (scrollRef.current) {
      scrollRef.current.scrollTop = scrollRef.current.scrollHeight;
    }
  }, [messages]);

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!input.trim()) return;
    onSendMessage(input);
    setInput("");
  };

  return (
    <section className="flex-1 flex flex-col bg-grabuge-black overflow-hidden relative">
      {/* Filigrane de fond pour le style */}
      <div className="absolute inset-0 pointer-events-none opacity-5 flex items-center justify-center overflow-hidden">
        <h1 className="font-display text-[200px] text-grabuge-white whitespace-nowrap rotate-45 select-none">
          GRABUGE_TERM
        </h1>
      </div>

      {/* Header Chat */}
      <div className="h-12 border-b-3 border-grabuge-white flex items-center px-4 bg-grabuge-surface z-10">
        <span className="font-mono text-gray-500 mr-2">Attached to:</span>
        <h3 className="font-mono font-bold text-grabuge-white text-lg">#{channel.name}</h3>
        <span className="ml-auto font-mono text-xs text-grabuge-acid animate-pulse">● LIVE_FEED</span>
      </div>

      {/* Zone Messages (Style Terminal) */}
      <div 
        ref={scrollRef}
        className="flex-1 overflow-y-auto p-4 font-mono text-sm space-y-1 z-10 scrollbar-thin"
      >
        {messages.map((msg) => (
          <div key={msg.id} className="break-words hover:bg-white/5 px-1 -mx-1">
            <span className="text-gray-500 text-xs mr-2">[{msg.timestamp}]</span>
            {msg.isSystem ? (
              <span className="text-grabuge-acid">*** {msg.content} ***</span>
            ) : (
              <>
                <span className={`font-bold mr-2 ${msg.author === 'Me' ? 'text-grabuge-acid' : 'text-blue-400'}`}>
                  &lt;{msg.author}&gt;
                </span>
                <span className="text-grabuge-white">{msg.content}</span>
              </>
            )}
          </div>
        ))}
      </div>

      {/* Input Command Prompt */}
      <div className="p-3 bg-grabuge-black border-t-3 border-grabuge-white z-10">
        <form onSubmit={handleSubmit} className="flex gap-2 items-center bg-grabuge-surface border-2 border-gray-700 px-2 py-2 focus-within:border-grabuge-acid focus-within:shadow-hard-acid transition-all">
          <span className="text-grabuge-acid font-mono font-bold">{`root@grabuge:~$`}</span>
          <input 
            type="text"
            value={input}
            onChange={(e) => setInput(e.target.value)}
            className="flex-1 bg-transparent border-none text-grabuge-white font-mono focus:outline-none placeholder:text-gray-700"
            placeholder={`echo "Message #${channel.name}"`}
            autoFocus
          />
          <button type="submit" className="hidden">Send</button> 
          {/* Le bouton est caché, on valide avec Entrée comme un vrai terminal */}
        </form>
      </div>
    </section>
  );
}