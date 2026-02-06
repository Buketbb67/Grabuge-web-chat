import React from 'react';
import { Server } from '../../../types/chat';

interface ServerListViewProps {
  servers: Server[];
  currentServerId: number;
  onSelectServer: (id: number) => void;
  onContextMenu: (e: React.MouseEvent, type: 'server', id: number) => void;
}

export default function ServerListView({ servers, currentServerId, onSelectServer, onContextMenu }: ServerListViewProps) {
  return (
    <div className="flex-1 overflow-y-auto p-2 space-y-3 custom-scrollbar">
      {servers.map((server) => (
        <button
          key={server.id}
          onClick={() => onSelectServer(server.id)}
          onContextMenu={(e) => onContextMenu(e, 'server', server.id)}
          className={`
            w-full h-16 border-2 flex items-center px-3 gap-3 transition-all relative overflow-hidden group
            ${server.id === currentServerId
              ? "border-grabuge-acid bg-grabuge-acid/10 shadow-[4px_4px_0px_0px_rgba(230,255,0,0.3)]"
              : "border-gray-800 hover:border-grabuge-white bg-black"
            }
          `}
        >
          <div className={`
            w-10 h-10 border-2 flex items-center justify-center font-black text-lg shrink-0
            ${server.id === currentServerId 
              ? "bg-grabuge-acid text-black border-black" 
              : "bg-gray-800 text-gray-400 border-gray-600 group-hover:text-white group-hover:border-white"
            }
          `}>
            {server.name.substring(0, 2).toUpperCase()}
          </div>
          
          <div className="flex flex-col items-start overflow-hidden">
             <span className={`font-mono text-sm font-bold truncate w-full text-left ${server.id === currentServerId ? "text-grabuge-acid" : "text-gray-300 group-hover:text-white"}`}>
               {server.name.toUpperCase()}
             </span>
             <span className="text-[10px] text-gray-600 font-mono italic">NODE_ID: {server.id.toString().padStart(4, '0')}</span>
          </div>

          {server.id === currentServerId && (
            <div className="absolute right-0 top-0 bottom-0 w-1 bg-grabuge-acid"></div>
          )}
        </button>
      ))}
    </div>
  );
}