interface InputProps extends React.InputHTMLAttributes<HTMLInputElement> {
  label?: string;
}

export default function Input({ label, className, ...props }: InputProps) {
  return (
    <div className="flex flex-col gap-2 w-full">
      {label && <label className="font-mono text-sm font-bold text-grabuge-acid uppercase">{label}</label>}
      <input 
        className={`bg-grabuge-surface border-3 border-grabuge-white text-grabuge-white p-3 font-mono focus:outline-none focus:border-grabuge-acid focus:shadow-hard-acid transition-all placeholder:text-gray-600 ${className}`}
        {...props}
      />
    </div>
  );
}