import React, { useRef, useEffect, useState } from 'react';
import { Message, Channel, User } from '../../types/chat';
import Button from '../../components/ui/Button';
import Input from '../../components/ui/Input';
import MarkdownDisplay from '../../components/ui/MarkdownDisplay';

interface ChatWindowProps {
  channel: Channel;
  messages: Message[];
  onSendMessage: (content: string) => void;
  onSendTyping: () => void;
  isTyping: boolean;
  currentUser?: User; 
  onDeleteMessage?: (id: string) => void;
  myRole: string;
}

export default function ChatWindow({ 
  channel, 
  messages, 
  onSendMessage,
  onSendTyping,
  isTyping,
  currentUser,
  onDeleteMessage,
  myRole
}: ChatWindowProps) {
  const bottomRef = useRef<HTMLDivElement>(null);
  const [inputValue, setInputValue] = useState("");

  useEffect(() => {
    bottomRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [messages, isTyping]);

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!inputValue.trim()) return;
    onSendMessage(inputValue);
    setInputValue("");
  };

  const role = (myRole || 'member').toLowerCase();
  const isAdminOrOwner = role === 'admin' || role === 'owner';

  return (
    <div className="flex flex-col h-full bg-grabuge-black w-full relative">
      <div className="h-14 border-b-3 border-grabuge-white flex items-center px-6 bg-grabuge-black shrink-0 z-10">
        <span className="text-grabuge-acid text-2xl mr-2 font-black">#</span>
        <h3 className="font-black text-xl text-grabuge-white uppercase tracking-tighter italic">{channel.name}</h3>
      </div>

      <div className="flex-1 overflow-y-auto p-6 space-y-6 custom-scrollbar">
        {messages.map((msg) => {
          const isAuthor = currentUser && String(msg.user_id) === String(currentUser.id);
          // Le bouton s'affiche si auteur OU admin/owner du serveur
          const canDelete = isAuthor || isAdminOrOwner;

          return (
            <div key={msg.id} className="flex flex-col gap-1 group relative">
              {!msg.isSystem && (
                <div className="flex items-baseline gap-2">
                  <span className={`font-mono text-[10px] font-black uppercase tracking-tighter ${isAuthor ? 'text-grabuge-acid' : 'text-white/40'}`}>
                    {msg.username}
                  </span>
                  <span className="text-[8px] text-gray-700 font-mono">
                    {new Date(msg.created_at).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}
                  </span>
                </div>
              )}
              
              <div className={`text-sm font-mono leading-relaxed pr-12 ${msg.isSystem ? 'text-grabuge-acid italic opacity-70' : 'text-gray-300'}`}>
                <MarkdownDisplay content={msg.content} />
              </div>

              {onDeleteMessage && canDelete && !msg.isSystem && (
                <button
                  onClick={() => { if(confirm("PERMANENTLY_PURGE_DATA?")) onDeleteMessage(msg.id); }}
                  className="absolute right-0 top-1 opacity-0 group-hover:opacity-100 transition-opacity text-[10px] text-grabuge-danger hover:underline font-black font-mono"
                >
                  [DEL]
                </button>
              )}
            </div>
          );
        })}
        <div ref={bottomRef} />
      </div>

      <div className="p-4 bg-grabuge-black border-t-3 border-grabuge-white">
        <form onSubmit={handleSubmit} className="flex gap-4">
          <Input 
            value={inputValue} 
            onChange={(e) => { setInputValue(e.target.value); if(e.target.value) onSendTyping(); }} 
            placeholder={`TX_INTO #${channel.name.toUpperCase()}...`} 
            className="flex-1" 
          />
          <Button type="submit" variant="primary">SEND_DATA</Button>
        </form>
      </div>
    </div>
  );
}