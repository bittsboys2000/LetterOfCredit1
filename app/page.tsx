'use client';

import { useState } from 'react';
import { ShieldCheck, RefreshCw, LogOut, User as UserIcon } from 'lucide-react';
import UploadForm from '@/components/UploadForm';
import DocumentList from '@/components/DocumentList';
import { useAuth } from '@/components/AuthContext';

export default function Home() {
  const { user, logout } = useAuth();
  const [refreshTrigger, setRefreshTrigger] = useState(0);

  const handleUploadSuccess = () => {
    setRefreshTrigger(prev => prev + 1);
  };

  if (!user) {
    return null;
  }

  return (
    <main className="min-h-screen bg-slate-50 text-slate-900 font-sans">
      {/* Header */}
      <header className="bg-white border-b border-slate-200 sticky top-0 z-10">
        <div className="max-w-5xl mx-auto px-6 h-16 flex items-center justify-between">
          <div className="flex items-center gap-2">
            <div className="bg-indigo-600 p-2 rounded-lg">
              <ShieldCheck className="w-6 h-6 text-white" />
            </div>
            <h1 className="text-xl font-bold bg-clip-text text-transparent bg-gradient-to-r from-indigo-600 to-violet-600">
              SecureDoc Exchange
            </h1>
          </div>
          
          <div className="flex items-center gap-4">
            <div className="flex items-center gap-2 text-sm text-slate-600 bg-slate-100 px-3 py-1.5 rounded-full">
              <UserIcon className="w-4 h-4" />
              <span className="font-medium">{user.name}</span>
              <span className="text-xs bg-indigo-100 text-indigo-700 px-2 py-0.5 rounded-full font-semibold">
                {user.role}
              </span>
            </div>
            
            <button 
              onClick={logout}
              className="p-2 hover:bg-slate-100 rounded-full text-slate-500 hover:text-red-600 transition-colors"
              title="Sign Out"
            >
              <LogOut className="w-5 h-5" />
            </button>
          </div>
        </div>
      </header>

      <div className="max-w-5xl mx-auto px-6 py-10 space-y-8">
        {/* Hero / Upload Section */}
        <section className="grid md:grid-cols-3 gap-8">
          {user.role === 'IMPORTER' ? (
            <div className="md:col-span-1 space-y-4">
              <h2 className="text-2xl font-semibold text-slate-800">Upload Document</h2>
              <p className="text-slate-600 text-sm leading-relaxed">
                Select a file to securely encrypt and store on the IPFS network. 
              </p>
              <UploadForm onSuccess={handleUploadSuccess} role={user.role} />
            </div>
          ) : (
            <div className="md:col-span-1 space-y-4">
              <h2 className="text-2xl font-semibold text-slate-800">Welcome</h2>
              <p className="text-slate-600 text-sm leading-relaxed">
                {user.role === 'IMPORTER_BANK' && "Review submitted documents from importers."}
                {user.role === 'EXPORTER_BANK' && "Approve or reject reviewed documents."}
                {user.role === 'EXPORTER' && "View and download approved documents."}
              </p>
              <div className="bg-indigo-50 border border-indigo-100 rounded-xl p-6 text-center">
                <ShieldCheck className="w-12 h-12 text-indigo-600 mx-auto mb-3" />
                <h3 className="font-medium text-indigo-900">Secure Access</h3>
                <p className="text-indigo-700 text-sm mt-1">Your documents are encrypted and safe.</p>
              </div>
            </div>
          )}

          {/* List Section */}
          <div className="md:col-span-2 space-y-4">
            <div className="flex items-center justify-between">
              <h2 className="text-2xl font-semibold text-slate-800">Stored Documents</h2>
              <button 
                onClick={() => setRefreshTrigger(prev => prev + 1)}
                className="p-2 hover:bg-slate-100 rounded-full transition-colors"
                title="Refresh List"
              >
                <RefreshCw className="w-5 h-5 text-slate-500" />
              </button>
            </div>
            <DocumentList key={refreshTrigger} role={user.role} />
          </div>
        </section>
      </div>
    </main>
  );
}
