'use client';

import { useState, useRef, ChangeEvent, FormEvent } from 'react';
import { Upload, Loader2, CheckCircle, AlertCircle, FileText, User } from 'lucide-react';

interface UploadFormProps {
  onSuccess: () => void;
  role: string;
  exporterId: string;
  exporterName: string;
}

export default function UploadForm({ onSuccess, role, exporterId, exporterName }: UploadFormProps) {
  const [file, setFile] = useState<File | null>(null);
  const [uploading, setUploading] = useState(false);
  const [status, setStatus] = useState<'idle' | 'success' | 'error'>('idle');
  const fileInputRef = useRef<HTMLInputElement>(null);

  // Only show upload form for IMPORTER role
  if (role !== 'IMPORTER') {
    return null;
  }

  const handleFileChange = (e: ChangeEvent<HTMLInputElement>) => {
    if (e.target.files && e.target.files[0]) {
      setFile(e.target.files[0]);
      setStatus('idle');
    }
  };

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    if (!file || !exporterId) {
      alert("Missing file or exporter configuration.");
      return;
    }

    setUploading(true);
    setStatus('idle');

    const formData = new FormData();
    formData.append('file', file);
    formData.append('exporterId', exporterId);

    try {
      const res = await fetch('/api/upload', {
        method: 'POST',
        body: formData,
      });

      if (!res.ok) throw new Error('Upload failed');

      setStatus('success');
      setFile(null);
      if (fileInputRef.current) fileInputRef.current.value = '';
      onSuccess();

      // Reset success message after 3 seconds
      setTimeout(() => setStatus('idle'), 3000);
    } catch (error) {
      console.error(error);
      setStatus('error');
    } finally {
      setUploading(false);
    }
  };

  return (
    <div className="bg-white p-6 rounded-2xl shadow-sm border border-slate-200 mb-8">
      <div className="flex items-center justify-between mb-4">
        <h2 className="text-lg font-semibold text-slate-800">Upload New Document</h2>
        <div className="flex items-center gap-2 text-sm text-indigo-600 bg-indigo-50 px-3 py-1 rounded-full">
          <User className="w-4 h-4" />
          <span>To: {exporterName}</span>
        </div>
      </div>

      <form onSubmit={handleSubmit} className="space-y-4">

        {/* File Upload Area */}
        <div
          className={`border-2 border-dashed rounded-xl p-8 flex flex-col items-center justify-center text-center transition-colors cursor-pointer
            ${file ? 'border-indigo-500 bg-indigo-50' : 'border-slate-300 hover:border-indigo-400 hover:bg-slate-50'}
          `}
          onClick={() => fileInputRef.current?.click()}
        >
          <input
            type="file"
            ref={fileInputRef}
            onChange={handleFileChange}
            className="hidden"
          />

          {file ? (
            <div className="flex flex-col items-center gap-2">
              <FileText className="w-10 h-10 text-indigo-600" />
              <span className="text-sm font-medium text-indigo-900 break-all">{file.name}</span>
              <span className="text-xs text-indigo-600">{(file.size / 1024).toFixed(1)} KB</span>
            </div>
          ) : (
            <div className="flex flex-col items-center gap-2 text-slate-400">
              <Upload className="w-10 h-10" />
              <span className="text-sm font-medium text-slate-600">Click to upload</span>
              <span className="text-xs">Any file type</span>
            </div>
          )}
        </div>

        <button
          type="submit"
          disabled={!file || uploading}
          className={`w-full py-2.5 px-4 rounded-lg font-medium flex items-center justify-center gap-2 transition-all
            ${!file || uploading
              ? 'bg-slate-100 text-slate-400 cursor-not-allowed'
              : 'bg-indigo-600 hover:bg-indigo-700 text-white shadow-md hover:shadow-lg'}
          `}
        >
          {uploading ? (
            <>
              <Loader2 className="w-4 h-4 animate-spin" />
              Encrypting & Uploading...
            </>
          ) : (
            <>
              Upload Securely
            </>
          )}
        </button>

        {status === 'success' && (
          <div className="flex items-center gap-2 text-sm text-emerald-600 bg-emerald-50 p-3 rounded-lg">
            <CheckCircle className="w-4 h-4" />
            Upload complete!
          </div>
        )}
        {status === 'error' && (
          <div className="flex items-center gap-2 text-sm text-red-600 bg-red-50 p-3 rounded-lg">
            <AlertCircle className="w-4 h-4" />
            Upload failed. Please try again.
          </div>
        )}
      </form>
    </div>
  );
}
