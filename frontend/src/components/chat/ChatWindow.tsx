import React, { useRef, useEffect, useState } from 'react';
import { Message, Channel } from '@/types/chat';
import Button from '../../components/ui/Button';
import Input from '../../components/ui/Input';

interface ChatWindowProps {
  channel: Channel;
  messages: Message[];
  onSendMessage: (content: string) => void;
}

export default function ChatWindow({ channel, messages, onSendMessage }: ChatWindowProps) {
  const bottomRef = useRef<HTMLDivElement>(null);
  const [inputValue, setInputValue] = useState("");

  // Scroll auto
  useEffect(() => {
    bottomRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [messages]);

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!inputValue.trim()) return;
    onSendMessage(inputValue);
    setInputValue("");
  };

  return (
    <div className="flex flex-col h-full bg-grabuge-black w-full relative">
      {/* Header Channel */}
      <div className="h-14 border-b-3 border-grabuge-white flex items-center px-6 bg-grabuge-black shrink-0 z-10">
        <span className="text-grabuge-acid font-mono text-2xl mr-2">#</span>
        <h3 className="font-display font-bold text-2xl text-grabuge-white italic uppercase">
          {channel.name}
        </h3>
        <div className="ml-auto flex gap-2">
            <div className="w-2 h-2 bg-grabuge-acid animate-pulse"></div>
            <div className="w-2 h-2 bg-grabuge-acid animate-pulse delay-75"></div>
            <div className="w-2 h-2 bg-grabuge-acid animate-pulse delay-150"></div>
        </div>
      </div>

      {/* Messages */}
      <div className="flex-1 overflow-y-auto p-6 space-y-6">
        {messages.map((msg) => (
          <div key={msg.id} className={`group flex flex-col ${msg.isSystem ? 'items-center my-4' : 'items-start'}`}>
            
            {/* Header du message */}
            {!msg.isSystem && (
               <div className="flex items-baseline gap-3 mb-1">
                 <span className="font-mono font-bold text-grabuge-acid text-sm border-b border-transparent group-hover:border-grabuge-acid transition-colors cursor-pointer">
                   {msg.username}
                 </span>
                 <span className="font-mono text-[10px] text-gray-600">
                   {new Date(msg.created_at).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}
                 </span>
               </div>
            )}

            {/* Contenu */}
            <div className={`
              max-w-[80%] font-mono text-sm leading-relaxed
              ${msg.isSystem 
                ? 'text-grabuge-acid text-center border border-grabuge-acid p-2 bg-grabuge-acid/5' 
                : 'text-grabuge-white'
              }
            `}>
              {msg.content}
            </div>
          </div>
        ))}
        <div ref={bottomRef} />
      </div>

      {/* Zone de saisie */}
      <div className="p-4 bg-grabuge-black border-t-3 border-grabuge-white">
        <form onSubmit={handleSubmit} className="flex gap-4">
          <Input 
            value={inputValue}
            onChange={(e) => setInputValue(e.target.value)}
            placeholder={`Message #${channel.name}...`}
            className="flex-1"
            autoFocus
          />
          <Button type="submit" variant="primary">
            SEND_MSG
          </Button>
        </form>
      </div>
    </div>
  );
}