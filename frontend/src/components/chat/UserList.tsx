import { User } from "../../types/chat";

interface UserListProps {
  users: User[];
}

export default function UserList({ users }: UserListProps) {
  return (
    <aside className="w-56 bg-grabuge-black border-l-3 border-grabuge-white flex flex-col h-full hidden md:flex">
      <div className="p-3 border-b-3 border-grabuge-white">
        <h2 className="font-mono font-bold text-grabuge-acid text-xs tracking-widest uppercase">
          // ONLINE_NODES [{users.length}]
        </h2>
      </div>

      <div className="flex-1 overflow-y-auto p-2">
        {users.map((user) => (
          <div key={user.id} className="flex items-center gap-2 py-1 font-mono text-sm">
            <span className={`w-2 h-2 ${user.isOnline ? 'bg-grabuge-acid' : 'bg-gray-600'}`}></span>
            <span className={user.isAdmin ? "text-grabuge-acid font-bold" : "text-grabuge-white"}>
              {user.username}
            </span>
            {user.isAdmin && <span className="text-[10px] text-gray-500">[ADM]</span>}
          </div>
        ))}
      </div>
    </aside>
  );
}