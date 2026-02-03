import React from 'react';
import { Channel } from '../../../types/chat';

interface ChannelListViewProps {
  channels: Channel[];
  currentChannelId: number;
  onSelectChannel: (id: number) => void;
  // Ajout du handler pour le clic droit
  onContextMenu: (e: React.MouseEvent, type: 'channel', id: number) => void; 
}

export default function ChannelListView({ channels, currentChannelId, onSelectChannel, onContextMenu }: ChannelListViewProps) {
  return (
    <div className="flex-1 overflow-y-auto p-2 space-y-2">
      {channels.map((channel) => (
        <button
          key={channel.id}
          onClick={() => onSelectChannel(channel.id)}
          // Détection du clic droit
          onContextMenu={(e) => onContextMenu(e, 'channel', channel.id)}
          className={`
            w-full text-left px-3 py-3 font-mono text-sm border-2 transition-all
            flex items-center justify-between group
            ${channel.id === currentChannelId
              ? "bg-grabuge-acid border-grabuge-acid text-grabuge-black shadow-hard-acid font-bold translate-x-[-2px] translate-y-[-2px]"
              : "bg-transparent border-transparent text-gray-400 hover:border-grabuge-white hover:text-grabuge-white"
            }
          `}
        >
          <span><span className="opacity-50 mr-2">#</span>{channel.name}</span>
          {channel.unreadCount ? (
            <span className="bg-grabuge-danger text-white text-[9px] px-1.5 py-0.5 border border-grabuge-black">
              {channel.unreadCount}
            </span>
          ) : null}
        </button>
      ))}
    </div>
  );
}