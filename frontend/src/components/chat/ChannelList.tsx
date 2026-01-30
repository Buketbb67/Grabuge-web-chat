import { Channel, User } from "../../types/chat";

interface ChannelListProps {
  channels: Channel[];
  currentChannelId: number;
  currentUser: User;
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
    <aside className="w-64 bg-grabuge-black border-r-3 border-grabuge-white flex flex-col h-full">
      {/* Header Colonne */}
      <div className="p-3 border-b-3 border-grabuge-white">
        <h2 className="font-mono font-bold text-grabuge-acid text-xs tracking-widest uppercase">
          // NET_CHANNELS
        </h2>
      </div>

      {/* Liste Scrollable */}
      <div className="flex-1 overflow-y-auto p-2 space-y-1">
        {channels.map((channel) => (
          <button
            key={channel.id}
            onClick={() => onSelectChannel(channel.id)}
            className={`w-full text-left font-mono text-sm px-2 py-1 truncate transition-colors ${
              currentChannelId === channel.id
                ? "bg-grabuge-white text-black font-bold"
                : "text-gray-400 hover:text-grabuge-white hover:bg-gray-900"
            }`}
          >
            <span className="opacity-50 mr-2">#</span>
            {channel.name}
            {channel.unreadCount && channel.unreadCount > 0 && (
              <span className="ml-2 text-grabuge-acid text-xs float-right">
                [{channel.unreadCount}]
              </span>
            )}
          </button>
        ))}
      </div>

      {/* Zone Admin (Bas de colonne) */}
      {currentUser.isAdmin && (
        <div className="p-2 border-t-3 border-grabuge-white">
          <button
            onClick={onCreateChannel}
            className="w-full border-2 border-grabuge-acid text-grabuge-acid font-mono text-xs py-2 hover:bg-grabuge-acid hover:text-black transition-colors uppercase"
          >
            [+ MKDIR_CHANNEL]
          </button>
        </div>
      )}
    </aside>
  );
}