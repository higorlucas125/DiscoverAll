import { useState, useRef } from 'react';
import { useParams, useNavigate } from 'react-router-dom';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { s3Service } from '../../services/s3';
import { Card } from '../../components/ui/Card';
import { Table } from '../../components/ui/Table';
import { Button } from '../../components/ui/Button';
import { Input } from '../../components/ui/Input';
import { Loading } from '../../components/common/Loading';
import { ErrorState } from '../../components/common/ErrorState';
import { EmptyState } from '../../components/common/EmptyState';
import { formatDate, formatSize } from '../../utils/formatters';

export function BucketDetailPage() {
  const { name: bucketName } = useParams<{ name: string }>();
  const navigate = useNavigate();
  const queryClient = useQueryClient();
  const fileInputRef = useRef<HTMLInputElement>(null);
  const [prefix, setPrefix] = useState('');
  const [uploading, setUploading] = useState(false);

  const {
    data: objects,
    isLoading,
    isError,
    error,
    refetch,
  } = useQuery({
    queryKey: ['objects', bucketName, prefix],
    queryFn: () => s3Service.listObjects(bucketName!, prefix || undefined),
    enabled: !!bucketName,
  });

  const deleteMutation = useMutation({
    mutationFn: ({ bucket, key }: { bucket: string; key: string }) =>
      s3Service.deleteObject(bucket, key),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['objects', bucketName, prefix] });
    },
  });

  const handleUpload = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file || !bucketName) return;

    setUploading(true);
    try {
      await s3Service.uploadObject(bucketName, file);
      queryClient.invalidateQueries({ queryKey: ['objects', bucketName, prefix] });
    } catch (err) {
      console.error('Upload failed:', err);
    } finally {
      setUploading(false);
      if (fileInputRef.current) {
        fileInputRef.current.value = '';
      }
    }
  };

  const handleDelete = (key: string) => {
    if (!bucketName) return;
    if (!window.confirm(`Are you sure you want to delete "${key}"?`)) return;
    deleteMutation.mutate({ bucket: bucketName, key });
  };

  const handleDownload = (key: string) => {
    if (!bucketName) return;
    const url = s3Service.getDownloadUrl(bucketName, key);
    window.open(url, '_blank');
  };

  if (isLoading) {
    return (
      <div>
        <PageHeader bucketName={bucketName} onBack={() => navigate('/s3/buckets')} />
        <Loading fullPage message="Loading objects..." />
      </div>
    );
  }

  if (isError) {
    return (
      <div>
        <PageHeader bucketName={bucketName} onBack={() => navigate('/s3/buckets')} />
        <ErrorState
          message={error instanceof Error ? error.message : 'Failed to load objects'}
          onRetry={() => refetch()}
        />
      </div>
    );
  }

  return (
    <div>
      <PageHeader bucketName={bucketName} onBack={() => navigate('/s3/buckets')}>
        <div className="flex items-center gap-3">
          <div className="relative">
            <input
              ref={fileInputRef}
              type="file"
              className="hidden"
              onChange={handleUpload}
            />
            <Button
              variant="primary"
              onClick={() => fileInputRef.current?.click()}
              loading={uploading}
              disabled={uploading}
            >
              + Upload
            </Button>
          </div>
        </div>
      </PageHeader>

      {/* Prefix filter */}
      <div className="mb-4">
        <Input
          label=""
          type="text"
          value={prefix}
          onChange={(e) => setPrefix(e.target.value)}
          placeholder="Filter by prefix..."
          className="max-w-xs"
        />
      </div>

      {!objects || objects.length === 0 ? (
        <Card>
          <EmptyState
            message={prefix ? 'No objects match this prefix.' : 'This bucket is empty. Upload your first file.'}
          />
        </Card>
      ) : (
        <Card>
          <Table
            headers={['Key', 'Content Type', 'Size', 'Last Modified', 'Actions']}
            rows={objects.map((obj) => [
              <span key={`key-${obj.key}`} className="font-mono text-xs truncate max-w-[200px] block" title={obj.key}>
                {obj.key}
              </span>,
              <span key={`type-${obj.key}`} className="text-xs">{obj.content_type || '-'}</span>,
              <span key={`size-${obj.key}`} className="text-xs">{formatSize(obj.content_length)}</span>,
              <span key={`modified-${obj.key}`} className="text-xs">{obj.last_modified ? formatDate(obj.last_modified) : '-'}</span>,
              <div key={`actions-${obj.key}`} className="flex gap-2">
                <Button
                  variant="ghost"
                  onClick={() => handleDownload(obj.key)}
                  className="text-xs px-2 py-1 text-blue-600 hover:text-blue-800"
                >
                  Download
                </Button>
                <Button
                  variant="ghost"
                  onClick={() => handleDelete(obj.key)}
                  loading={deleteMutation.isPending}
                  className="text-xs px-2 py-1 text-red-600 hover:text-red-800"
                >
                  Delete
                </Button>
              </div>,
            ])}
          />
        </Card>
      )}
    </div>
  );
}

function PageHeader({
  bucketName,
  onBack,
  children,
}: {
  bucketName?: string;
  onBack: () => void;
  children?: React.ReactNode;
}) {
  return (
    <div className="flex items-center justify-between mb-6">
      <div>
        <button
          onClick={onBack}
          className="text-sm text-orange-500 hover:text-orange-600 mb-1 flex items-center gap-1"
        >
          &larr; Back to Buckets
        </button>
        <h1 className="text-2xl font-bold text-gray-900">{bucketName || 'Bucket'}</h1>
        <p className="text-gray-500 mt-1">Objects in this S3 bucket</p>
      </div>
      {children}
    </div>
  );
}
