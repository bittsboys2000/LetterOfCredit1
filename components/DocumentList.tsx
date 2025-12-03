'use client';

import { useState, useEffect } from 'react';
import { FileText, Download, Lock, ExternalLink, Loader2, CheckCircle, XCircle, Eye } from 'lucide-react';

interface Document {
  id: string;
  name: string;
  cid: string;
  size: number;
  createdAt: string;
  mimeType: string;
  status: 'SUBMITTED' | 'REVIEWED' | 'APPROVED' | 'REJECTED';
}

export default function DocumentList({ role }: { role: string }) {
  const [documents, setDocuments] = useState<Document[]>([]);
  const [loading, setLoading] = useState(true);
  const [actionLoading, setActionLoading] = useState<string | null>(null);

  useEffect(() => {
    fetchDocuments();
  }, []);

  const fetchDocuments = async () => {
    try {
      setLoading(true);
      const res = await fetch('/api/documents');
      if (res.ok) {
        const data = await res.json();
        setDocuments(data);
      }
    } catch (error) {
      console.error(error);
    } finally {
      setLoading(false);
    }
  };

  const handleStatusUpdate = async (docId: string, action: 'review' | 'approve' | 'reject') => {
    try {
      setActionLoading(docId);
      const res = await fetch(`/api/documents/${docId}/${action}`, {
        method: 'POST',
      });
      
      if (res.ok) {
        await fetchDocuments();
      } else {
        const error = await res.text();
        alert(`Action failed: ${error}`);
      }
    } catch (error) {
      console.error(error);
      alert('Action failed');
    } finally {
      setActionLoading(null);
    }
  };

  const getStatusBadge = (status: string) => {
    switch (status) {
      case 'APPROVED':
        return <span className="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full text-xs font-medium bg-emerald-100 text-emerald-800"><CheckCircle className="w-3 h-3" /> Approved</span>;
      case 'REJECTED':
        return <span className="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full text-xs font-medium bg-red-100 text-red-800"><XCircle className="w-3 h-3" /> Rejected</span>;
      case 'REVIEWED':
        return <span className="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full text-xs font-medium bg-blue-100 text-blue-800"><Eye className="w-3 h-3" /> Reviewed</span>;
      default:
        return <span className="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full text-xs font-medium bg-slate-100 text-slate-800">Submitted</span>;
    }
  };

  if (loading) {
    return (
      <div className="flex justify-center py-12">
        <Loader2 className="w-8 h-8 text-indigo-600 animate-spin" />
      </div>
    );
  }

  if (documents.length === 0) {
    return (
      <div className="text-center py-12 bg-white rounded-2xl border border-slate-200 border-dashed">
        <div className="bg-slate-50 p-4 rounded-full inline-block mb-3">
          <FileText className="w-8 h-8 text-slate-400" />
        </div>
        <h3 className="text-slate-900 font-medium">No documents yet</h3>
        <p className="text-slate-500 text-sm mt-1">Upload your first secure document</p>
      </div>
    );
  }

  return (
    <div className="bg-white rounded-2xl shadow-sm border border-slate-200 overflow-hidden">
      <div className="overflow-x-auto">
        <table className="w-full text-left text-sm">
          <thead className="bg-slate-50 border-b border-slate-200">
            <tr>
              <th className="px-6 py-4 font-semibold text-slate-700">Name</th>
              <th className="px-6 py-4 font-semibold text-slate-700">Status</th>
              <th className="px-6 py-4 font-semibold text-slate-700">Size</th>
              <th className="px-6 py-4 font-semibold text-slate-700">Date</th>
              <th className="px-6 py-4 font-semibold text-slate-700">CID</th>
              <th className="px-6 py-4 font-semibold text-slate-700 text-right">Actions</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-slate-100">
            {documents.map((doc) => (
              <tr key={doc.id} className="hover:bg-slate-50 transition-colors">
                <td className="px-6 py-4">
                  <div className="flex items-center gap-3">
                    <div className="bg-indigo-100 p-2 rounded-lg">
                      <FileText className="w-5 h-5 text-indigo-600" />
                    </div>
                    <span className="font-medium text-slate-900">{doc.name}</span>
                  </div>
                </td>
                <td className="px-6 py-4">
                  {getStatusBadge(doc.status)}
                </td>
                <td className="px-6 py-4 text-slate-600">
                  {(doc.size / 1024).toFixed(1)} KB
                </td>
                <td className="px-6 py-4 text-slate-600">
                  {new Date(doc.createdAt).toLocaleDateString()}
                </td>
                <td className="px-6 py-4">
                  <div className="flex items-center gap-1 text-xs font-mono text-slate-500 bg-slate-100 px-2 py-1 rounded w-fit">
                    <Lock className="w-3 h-3" />
                    {doc.cid.substring(0, 8)}...{doc.cid.substring(doc.cid.length - 8)}
                  </div>
                </td>
                <td className="px-6 py-4 text-right">
                  <div className="flex items-center justify-end gap-2">
                    {/* View Action (All roles can view) */}
                    {/* View Action (All roles can view) */}
                      <a 
                        href={`/api/documents/${doc.id}/download?inline=true`}
                        target="_blank"
                        rel="noopener noreferrer"
                        className="inline-flex items-center gap-2 px-3 py-1.5 bg-white border border-slate-200 hover:border-indigo-300 hover:text-indigo-600 text-slate-700 rounded-lg text-xs font-medium transition-all shadow-sm hover:shadow"
                      >
                        <ExternalLink className="w-3.5 h-3.5" />
                        View
                      </a>

                    {/* Download Action (Only Importer/Exporter) */}
                    {(role === 'IMPORTER' || role === 'EXPORTER') && (
                      <a 
                        href={`/api/documents/${doc.id}/download`}
                        className="inline-flex items-center gap-2 px-3 py-1.5 bg-white border border-slate-200 hover:border-indigo-300 hover:text-indigo-600 text-slate-700 rounded-lg text-xs font-medium transition-all shadow-sm hover:shadow"
                      >
                        <Download className="w-3.5 h-3.5" />
                        Download
                      </a>
                    )}

                    {/* Review Action (Importer Bank) */}
                    {role === 'IMPORTER_BANK' && doc.status === 'SUBMITTED' && (
                      <button
                        onClick={() => handleStatusUpdate(doc.id, 'review')}
                        disabled={actionLoading === doc.id}
                        className="inline-flex items-center gap-2 px-3 py-1.5 bg-blue-50 border border-blue-200 hover:bg-blue-100 text-blue-700 rounded-lg text-xs font-medium transition-all shadow-sm hover:shadow"
                      >
                        {actionLoading === doc.id ? <Loader2 className="w-3.5 h-3.5 animate-spin" /> : <Eye className="w-3.5 h-3.5" />}
                        Review
                      </button>
                    )}

                    {/* Approve/Reject Action (Exporter Bank) */}
                    {role === 'EXPORTER_BANK' && doc.status === 'REVIEWED' && (
                      <>
                        <button
                          onClick={() => handleStatusUpdate(doc.id, 'approve')}
                          disabled={actionLoading === doc.id}
                          className="inline-flex items-center gap-2 px-3 py-1.5 bg-emerald-50 border border-emerald-200 hover:bg-emerald-100 text-emerald-700 rounded-lg text-xs font-medium transition-all shadow-sm hover:shadow"
                        >
                          {actionLoading === doc.id ? <Loader2 className="w-3.5 h-3.5 animate-spin" /> : <CheckCircle className="w-3.5 h-3.5" />}
                          Approve
                        </button>
                        <button
                          onClick={() => handleStatusUpdate(doc.id, 'reject')}
                          disabled={actionLoading === doc.id}
                          className="inline-flex items-center gap-2 px-3 py-1.5 bg-red-50 border border-red-200 hover:bg-red-100 text-red-700 rounded-lg text-xs font-medium transition-all shadow-sm hover:shadow"
                        >
                          {actionLoading === doc.id ? <Loader2 className="w-3.5 h-3.5 animate-spin" /> : <XCircle className="w-3.5 h-3.5" />}
                          Reject
                        </button>
                      </>
                    )}
                  </div>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}
