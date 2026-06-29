import { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { s3Service } from '../../services/s3';
import { Card } from '../../components/ui/Card';
import { Button } from '../../components/ui/Button';
import { Input } from '../../components/ui/Input';
import { Modal } from '../../components/ui/Modal';
import { Loading } from '../../components/common/Loading';
import { ErrorState } from '../../components/common/ErrorState';
import { EmptyState } from '../../components/common/EmptyState';
import { formatDate } from '../../utils/formatters';

export function BucketsPage() {
  const navigate = useNavigate();
  const queryClient = useQueryClient();
  const [isCreateOpen, setIsCreateOpen] = useState(false);
  const [newBucketName, setNewBucketName] = useState('');
  const [createError, setCreateError] = useState('');

  const {
    data: buckets,
    isLoading,
    isError,
    error,
    refetch,
  } = useQuery({
    queryKey: ['buckets'],
    queryFn: s3Service.listBuckets,
  });

  const createMutation = useMutation({
    mutationFn: s3Service.createBucket,
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['buckets'] });
      setNewBucketName('');
      setIsCreateOpen(false);
      setCreateError('');
    },
    onError: (err: Error) => {
      setCreateError(err.message || 'Failed to create bucket');
    },
  });

  const handleCreateBucket = () => {
    if (!newBucketName.trim()) {
      setCreateError('Bucket name is required');
      return;
    }
    setCreateError('');
    createMutation.mutate({ name: newBucketName.trim() });
  };

  if (isLoading) {
    return (
      <div>
        <PageHeader />
        <Loading fullPage message="Loading buckets..." />
      </div>
    );
  }

  if (isError) {
    return (
      <div>
        <PageHeader />
        <ErrorState
          message={error instanceof Error ? error.message : 'Failed to load buckets'}
          onRetry={() => refetch()}
        />
      </div>
    );
  }

  return (
    <div>
      <PageHeader>
        <Button variant="primary" onClick={() => setIsCreateOpen(true)}>
          + Create Bucket
        </Button>
      </PageHeader>

      {!buckets || buckets.length === 0 ? (
        <Card>
          <EmptyState
            message="No buckets yet. Create your first bucket to get started."
            action={
              <Button variant="primary" onClick={() => setIsCreateOpen(true)}>
                + Create Bucket
              </Button>
            }
          />
        </Card>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4">
          {buckets.map((bucket) => (
            <Card
              key={bucket.name}
              className="cursor-pointer hover:shadow-md transition-shadow"
              onClick={() => navigate(`/s3/buckets/${bucket.name}`)}
            >
              <div className="flex items-start gap-3">
                <div className="w-10 h-10 rounded-lg bg-red-100 flex items-center justify-center text-lg">
                  🪣
                </div>
                <div className="flex-1 min-w-0">
                  <h3 className="text-sm font-semibold text-gray-900 truncate">{bucket.name}</h3>
                  <p className="text-xs text-gray-500 mt-1">
                    Created {bucket.created_at ? formatDate(bucket.created_at) : 'N/A'}
                  </p>
                  {bucket.object_count !== undefined && (
                    <p className="text-xs text-gray-500 mt-1">
                      {bucket.object_count} objects
                    </p>
                  )}
                  <p className="text-xs text-gray-400 mt-1">Owner: {bucket.owner_email}</p>
                </div>
              </div>
            </Card>
          ))}
        </div>
      )}

      {/* Create Bucket Modal */}
      <Modal
        isOpen={isCreateOpen}
        onClose={() => {
          setIsCreateOpen(false);
          setCreateError('');
          setNewBucketName('');
        }}
        title="Create Bucket"
      >
        <Input
          label="Bucket Name"
          value={newBucketName}
          onChange={(e) => setNewBucketName(e.target.value)}
          placeholder="my-unique-bucket-name"
          error={createError}
        />
        <div className="flex justify-end gap-3 mt-4">
          <Button
            variant="ghost"
            onClick={() => {
              setIsCreateOpen(false);
              setCreateError('');
              setNewBucketName('');
            }}
          >
            Cancel
          </Button>
          <Button
            variant="primary"
            onClick={handleCreateBucket}
            loading={createMutation.isPending}
            disabled={createMutation.isPending}
          >
            Create
          </Button>
        </div>
      </Modal>
    </div>
  );
}

function PageHeader({ children }: { children?: React.ReactNode }) {
  return (
    <div className="flex items-center justify-between mb-6">
      <div>
        <h1 className="text-2xl font-bold text-gray-900">Buckets</h1>
        <p className="text-gray-500 mt-1">S3 object storage buckets</p>
      </div>
      {children}
    </div>
  );
}
