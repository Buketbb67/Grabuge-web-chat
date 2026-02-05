import React, { useRef, useEffect, useState } from 'react';
import { Message, Channel, User } from '../../types/chat';
import Button from '../../components/ui/Button';
import Input from '../../components/ui/Input';
// IMPORTER LE COMPOSANT
import MarkdownDisplay from '../../components/ui/MarkdownDisplay';

interface ChatWindowProps {
  channel: Channel;
  messages: Message[];
  onSendMessage: (content: string) => void;
  onSendTyping: () => void;
  isTyping: boolean;
  currentUser?: User; 
  onDeleteMessage?: (id: string) => void;
}

export default function ChatWindow({ 
  channel, 
  messages, 
  onSendMessage,
  onSendTyping,
  isTyping,
  currentUser,
  onDeleteMessage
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

  const handleInputChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    setInputValue(e.target.value);
    if (e.target.value.length > 0) onSendTyping();
  };

  return (
    <div className="flex flex-col h-full bg-grabuge-black w-full relative">
      <div className="h-14 border-b-3 border-grabuge-white flex items-center px-6 bg-grabuge-black shrink-0 z-10">
        <span className="text-grabuge-acid font-mono text-2xl mr-2">#</span>
        <h3 className="font-display font-bold text-2xl text-grabuge-white italic uppercase">{channel.name}</h3>
      </div>

      <div className="flex-1 overflow-y-auto p-6 space-y-6">
        {messages.map((msg) => {
          const canDelete = currentUser && (String(msg.user_id) === String(currentUser.id) || currentUser.isAdmin);

          return (
            <div key={msg.id} className={`group flex flex-col ${msg.isSystem ? 'items-center my-4' : 'items-start'} relative pr-10`}>
              {!msg.isSystem && (
                 <div className="flex items-baseline gap-3 mb-1">
                   <span className={`font-mono font-bold text-sm border-b border-transparent transition-colors cursor-pointer ${String(msg.user_id) === String(currentUser?.id) ? "text-grabuge-acid" : "text-grabuge-white hover:border-grabuge-white"}`}>
                     {msg.username}
                   </span>
                   <span className="font-mono text-[10px] text-gray-600">
                     {new Date(msg.created_at).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}
                   </span>
                 </div>
              )}
              
              {/* MODIFICATION ICI : On utilise MarkdownDisplay au lieu d'afficher msg.content directement */}
              <div className={`max-w-full ${msg.isSystem ? 'text-grabuge-acid text-center border border-grabuge-acid p-2 bg-grabuge-acid/5 font-mono text-sm' : 'text-grabuge-white'}`}>
                {msg.isSystem ? (
                    msg.content // Les messages système restent en texte brut souvent
                ) : (
                    // On passe le contenu au parser Markdown
                    <MarkdownDisplay content={msg.content} />
                )}
              </div>

              {canDelete && onDeleteMessage && !msg.isSystem && (
                 <button
                   onClick={() => { if(confirm("CONFIRM DELETE MESSAGE?")) onDeleteMessage(msg.id); }}
                   className="absolute right-0 top-0 opacity-0 group-hover:opacity-100 transition-opacity text-[10px] text-grabuge-danger hover:underline font-mono uppercase"
                   title="Delete message"
                 >
                   [DEL]
                 </button>
              )}
            </div>
          );
        })}

        {isTyping && (
            <div className="flex items-center gap-2 text-grabuge-acid font-mono text-xs animate-pulse opacity-70 mt-4">
                <span className="w-1 h-1 bg-grabuge-acid rounded-full"></span>
                <span className="w-1 h-1 bg-grabuge-acid rounded-full animation-delay-75"></span>
                <span className="w-1 h-1 bg-grabuge-acid rounded-full animation-delay-150"></span>
                <span className="ml-2 uppercase">... Someone is typing</span>
            </div>
        )}
        <div ref={bottomRef} />
      </div>

      <div className="p-4 bg-grabuge-black border-t-3 border-grabuge-white">
        <form onSubmit={handleSubmit} className="flex gap-4">
          <Input value={inputValue} onChange={handleInputChange} placeholder={`Message #${channel.name}... (Markdown supported)`} className="flex-1" autoFocus />
          <Button type="submit" variant="primary">SEND_MSG</Button>
        </form>
      </div>
    </div>
  );
}