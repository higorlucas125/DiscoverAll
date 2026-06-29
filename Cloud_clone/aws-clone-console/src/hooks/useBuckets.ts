import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { s3Service } from '../services/s3';
import type { CreateBucketRequest } from '../types/s3';

export function useBuckets() {
  const queryClient = useQueryClient();

  const query = useQuery({
    queryKey: ['buckets'],
    queryFn: s3Service.listBuckets,
  });

  const createMutation = useMutation({
    mutationFn: (data: CreateBucketRequest) => s3Service.createBucket(data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['buckets'] });
    },
  });

  return {
    buckets: query.data ?? [],
    isLoading: query.isLoading,
    isError: query.isError,
    error: query.error,
    refetch: query.refetch,
    createBucket: createMutation.mutateAsync,
    isCreating: createMutation.isPending,
  };
}
