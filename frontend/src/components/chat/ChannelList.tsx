import React from 'react';
import { Channel, User } from '../../types/chat';

interface ChannelListProps {
  channels: Channel[];
  currentChannelId: number;
  currentUser?: User;
  onSelectChannel: (id: number) => void;
  onCreateChannel: () => void;
}

export default function ChannelList({ 
  channels, 
  currentChannelId, 
  currentUser, 
  onSelectChannel,
  onCreateChannel 
}: ChannelListProps) {
  return (
    <div className="flex flex-col h-full bg-grabuge-black w-full border-r-3 border-grabuge-white">
      {/* Header */}
      <div className="p-4 border-b-3 border-grabuge-white bg-grabuge-surface">
        <h2 className="font-display font-black italic text-xl text-grabuge-white tracking-tighter">
          CHANNELS
        </h2>
        <div className="font-mono text-[10px] text-gray-500 mt-1">
          USER: <span className="text-grabuge-acid uppercase">{currentUser?.username || "GHOST"}</span>
        </div>
      </div>

      {/* Liste */}
      <div className="flex-1 overflow-y-auto p-2 space-y-2">
        {channels.map((channel) => (
          <button
            key={channel.id}
            onClick={() => onSelectChannel(channel.id)}
            className={`
              w-full text-left px-3 py-3 font-mono text-sm border-2 transition-all
              flex items-center justify-between group
              ${channel.id === currentChannelId
                ? "bg-grabuge-acid border-grabuge-acid text-grabuge-black shadow-hard-acid font-bold translate-x-[-2px] translate-y-[-2px]"
                : "bg-transparent border-transparent text-gray-400 hover:border-grabuge-white hover:text-grabuge-white"
              }
            `}
          >
            <span>
              <span className="opacity-50 mr-2">#</span>
              {channel.name}
            </span>
            {channel.unreadCount && channel.unreadCount > 0 ? (
              <span className="bg-grabuge-danger text-white text-[9px] px-1.5 py-0.5 border border-grabuge-black">
                {channel.unreadCount}
              </span>
            ) : null}
          </button>
        ))}
      </div>

      {/* Footer Admin */}
      {currentUser?.isAdmin && (
        <div className="p-3 border-t-3 border-grabuge-white bg-grabuge-black">
          <button
            onClick={onCreateChannel}
            className="w-full py-2 bg-grabuge-surface border-2 border-dashed border-gray-600 text-gray-400 font-mono text-xs hover:border-grabuge-acid hover:text-grabuge-acid hover:bg-black transition-colors"
          >
            + CREATE_CHANNEL
          </button>
        </div>
      )}
    </div>
  );
}