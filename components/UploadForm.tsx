'use client';

import { useState, useRef, useEffect, ChangeEvent, FormEvent } from 'react';
import { Upload, Loader2, CheckCircle, AlertCircle, FileText, User } from 'lucide-react';

export default function UploadForm({ onSuccess, role }: { onSuccess: () => void; role: string }) {
  const [file, setFile] = useState<File | null>(null);
  const [uploading, setUploading] = useState(false);
  const [status, setStatus] = useState<'idle' | 'success' | 'error'>('idle');
  const fileInputRef = useRef<HTMLInputElement>(null);

  const [exporters, setExporters] = useState<{ id: string, name: string }[]>([]);
  const [selectedExporter, setSelectedExporter] = useState('');

  useEffect(() => {
    if (role === 'IMPORTER') {
      fetch('/api/users/exporters')
        .then(res => res.json())
        .then(data => {
          if (Array.isArray(data)) {
            setExporters(data);
          }
        })
        .catch(err => console.error(err));
    }
  }, [role]);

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
    if (!file || !selectedExporter) {
      alert("Please select a file and an exporter.");
      return;
    }

    setUploading(true);
    setStatus('idle');

    const formData = new FormData();
    formData.append('file', file);
    formData.append('exporterId', selectedExporter);

    try {
      const res = await fetch('/api/upload', {
        method: 'POST',
        body: formData,
      });

      if (!res.ok) throw new Error('Upload failed');

      setStatus('success');
      setFile(null);
      setSelectedExporter('');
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
      <h2 className="text-lg font-semibold text-slate-800 mb-4">Upload New Document</h2>
      <form onSubmit={handleSubmit} className="space-y-4">

        {/* Exporter Selection */}
        <div>
          <label className="block text-sm font-medium text-slate-700 mb-2">Select Exporter</label>
          <div className="relative">
            <User className="absolute left-3 top-1/2 -translate-y-1/2 w-5 h-5 text-slate-400" />
            <select
              value={selectedExporter}
              onChange={(e) => setSelectedExporter(e.target.value)}
              className="w-full pl-10 pr-4 py-2.5 border border-slate-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-transparent bg-white text-slate-900 appearance-none"
              required
            >
              <option value="">Choose an Exporter...</option>
              {exporters.map(exp => (
                <option key={exp.id} value={exp.id}>{exp.name}</option>
              ))}
            </select>
          </div>
        </div>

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
          disabled={!file || !selectedExporter || uploading}
          className={`w-full py-2.5 px-4 rounded-lg font-medium flex items-center justify-center gap-2 transition-all
            ${!file || !selectedExporter || uploading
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
