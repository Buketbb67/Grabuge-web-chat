import { User } from "../../types/chat";

interface UserListProps {
  users: User[];
  onContextMenu?: (e: React.MouseEvent, type: 'user', id: number) => void;
}

export default function UserList({ users, onContextMenu }: UserListProps) {
  
  // Fonction utilitaire pour normaliser le rôle
  const getRole = (u: User) => (u.role || "").toLowerCase();

  // Logique de tri : Owner > Admin > Autres > Alphabétique
  const sortedUsers = [...users].sort((a, b) => {
    const roleA = getRole(a);
    const roleB = getRole(b);

    // 1. Owner toujours premier
    if (roleA === 'owner' && roleB !== 'owner') return -1;
    if (roleA !== 'owner' && roleB === 'owner') return 1;

    // 2. Admin ensuite
    if (roleA === 'admin' && roleB !== 'admin') return -1;
    if (roleA !== 'admin' && roleB === 'admin') return 1;

    // 3. Alphabétique
    return a.username.localeCompare(b.username);
  });

  return (
    <div className="h-full flex flex-col bg-grabuge-black border-l-3 border-grabuge-white">
      <div className="h-14 border-b-3 border-grabuge-white flex items-center px-4 shrink-0 bg-grabuge-black">
        <h3 className="font-display font-bold text-lg text-grabuge-white italic">
          MEMBERS <span className="text-xs font-mono font-normal opacity-50 ml-1">[{users.length}]</span>
        </h3>
      </div>
      
      <div className="flex-1 overflow-y-auto p-4 space-y-1">
        {sortedUsers.map((user) => {
          const role = getRole(user);
          let roleLabel = "OPERATIVE";
          let roleColorClass = "text-gray-500";
          let badgeBorder = "border-gray-600 bg-gray-800 text-gray-400"; // Par défaut

          if (role === 'owner') {
             roleLabel = "OWNER"; // <--- Affichage explicite
             roleColorClass = "text-grabuge-acid font-bold"; // Couleur spéciale
             badgeBorder = "border-grabuge-acid bg-grabuge-acid text-black font-bold";
          } else if (role === 'admin') {
             roleLabel = "ADMIN";
             roleColorClass = "text-white";
             badgeBorder = "border-white bg-white/10 text-white";
          }

          return (
            <div 
              key={user.id} 
              onContextMenu={(e) => onContextMenu && onContextMenu(e, 'user', user.id)}
              className="group flex items-center gap-3 p-2 hover:bg-grabuge-white/5 cursor-pointer transition-colors border border-transparent hover:border-grabuge-white/20"
            >
              {/* Avatar */}
              <div className={`w-8 h-8 flex items-center justify-center font-mono text-xs border ${badgeBorder}`}>
                 {user.username.slice(0, 2).toUpperCase()}
              </div>
              
              <div className="flex flex-col">
                <span className={`font-mono text-sm ${role === 'owner' ? 'text-grabuge-acid' : 'text-grabuge-white'}`}>
                  {user.username}
                </span>
                
                {/* Label du Rôle */}
                <span className={`text-[10px] uppercase font-mono leading-none ${roleColorClass}`}>
                  {roleLabel}
                </span>
              </div>

              {/* Status dot */}
              <div className={`ml-auto w-1.5 h-1.5 ${user.isOnline ? 'bg-grabuge-acid shadow-[0_0_5px_#E6FF00]' : 'bg-gray-700'}`}></div>
            </div>
          );
        })}
      </div>
    </div>
  );
}