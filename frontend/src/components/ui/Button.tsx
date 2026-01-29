interface ButtonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: 'primary' | 'secondary' | 'danger';
}

export default function Button({ children, variant = 'primary', className, ...props }: ButtonProps) {
  const baseStyle = "font-mono font-bold py-3 px-6 border-3 transition-all active:translate-x-[2px] active:translate-y-[2px] active:shadow-none uppercase tracking-wider";
  
  const variants = {
    primary: "bg-grabuge-acid text-black border-grabuge-acid shadow-hard hover:bg-white hover:border-white hover:shadow-hard-acid",
    secondary: "bg-transparent text-grabuge-white border-grabuge-white shadow-hard hover:bg-grabuge-white hover:text-black",
    danger: "bg-grabuge-danger text-white border-grabuge-danger shadow-hard hover:bg-red-600"
  };

  return (
    <button 
      className={`${baseStyle} ${variants[variant]} ${className}`} 
      {...props}
    >
      {children}
    </button>
  );
}