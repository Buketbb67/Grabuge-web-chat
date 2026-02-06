import React from 'react';
import ReactMarkdown from 'react-markdown';
import remarkGfm from 'remark-gfm';

interface MarkdownDisplayProps {
  content: string;
  className?: string;
}

export default function MarkdownDisplay({ content, className = "" }: MarkdownDisplayProps) {
  return (
    <div className={`markdown-content break-words text-sm font-mono ${className}`}>
      <ReactMarkdown
        remarkPlugins={[remarkGfm]}
        components={{
          // 1. Paragraphes
          p: ({node, ...props}) => <p className="mb-1 last:mb-0 leading-relaxed" {...props} />,
          
          // 2. Liens
          a: ({node, ...props}) => (
            <a 
              className="text-grabuge-acid hover:underline decoration-grabuge-acid/50 underline-offset-2 break-all" 
              target="_blank" 
              rel="noopener noreferrer" 
              {...props} 
            />
          ),

          // 3. Listes
          ul: ({node, ...props}) => <ul className="list-disc pl-5 my-2 space-y-1 marker:text-grabuge-acid" {...props} />,
          ol: ({node, ...props}) => <ol className="list-decimal pl-5 my-2 space-y-1 marker:text-grabuge-acid" {...props} />,
          li: ({node, ...props}) => <li className="pl-1" {...props} />,

          // 4. Titres
          h1: ({node, ...props}) => <h1 className="text-xl font-bold mt-4 mb-2 border-b border-gray-700 pb-1" {...props} />,
          h2: ({node, ...props}) => <h2 className="text-lg font-bold mt-3 mb-2" {...props} />,
          h3: ({node, ...props}) => <h3 className="text-base font-bold mt-2 mb-1" {...props} />,

          // 5. Citations
          blockquote: ({node, ...props}) => (
            <blockquote className="border-l-4 border-grabuge-acid pl-4 py-1 my-2 bg-white/5 italic text-gray-300 rounded-r" {...props} />
          ),

          // 6. Code (Inline et Blocs)
          code: ({ node, className, children, ...props }: any) => {
            const match = /language-(\w+)/.exec(className || '')
            const isInline = !match && !String(children).includes('\n');
            
            if (isInline) {
               return (
                 <code className="bg-gray-800 text-grabuge-acid px-1.5 py-0.5 rounded text-xs font-bold border border-gray-700" {...props}>
                   {children}
                 </code>
               )
            }

            return (
              <div className="my-2 relative group">
                  <div className="absolute top-0 right-0 bg-gray-700 text-[10px] px-2 py-0.5 text-gray-300 rounded-bl opacity-50 uppercase tracking-widest pointer-events-none">
                      CODE
                  </div>
                  <pre className="bg-black/50 border border-gray-700 p-3 rounded overflow-x-auto text-xs text-gray-300 scrollbar-thin scrollbar-thumb-gray-600 scrollbar-track-transparent">
                      <code className={className} {...props}>
                          {children}
                      </code>
                  </pre>
              </div>
            )
          },

          // 7. Tableaux
          table: ({node, ...props}) => <div className="overflow-x-auto my-2"><table className="min-w-full border-collapse border border-gray-700 text-xs" {...props} /></div>,
          thead: ({node, ...props}) => <thead className="bg-gray-800 text-grabuge-acid" {...props} />,
          tbody: ({node, ...props}) => <tbody className="bg-black/20" {...props} />,
          tr: ({node, ...props}) => <tr className="border-b border-gray-700" {...props} />,
          th: ({node, ...props}) => <th className="border border-gray-700 px-3 py-2 text-left font-bold" {...props} />,
          td: ({node, ...props}) => <td className="border border-gray-700 px-3 py-2" {...props} />,
          
          // 8. Autres
          hr: ({node, ...props}) => <hr className="border-gray-700 my-4" {...props} />,
          img: ({node, ...props}) => (
              // eslint-disable-next-line @next/next/no-img-element
              <img className="max-w-full h-auto rounded border border-gray-700 my-2 opacity-90 hover:opacity-100 transition-opacity" alt={props.alt || ''} {...props} />
          ),
        }}
      >
        {content}
      </ReactMarkdown>
    </div>
  );
}