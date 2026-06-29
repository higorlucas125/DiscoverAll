import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { s3Service } from '../services/s3';

export function useObjects(bucketName: string, prefix?: string) {
  const queryClient = useQueryClient();

  const query = useQuery({
    queryKey: ['objects', bucketName, prefix],
    queryFn: () => s3Service.listObjects(bucketName, prefix),
    enabled: !!bucketName,
  });

  const uploadMutation = useMutation({
    mutationFn: ({ bucket, file }: { bucket: string; file: File }) =>
      s3Service.uploadObject(bucket, file),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['objects', bucketName, prefix] });
    },
  });

  const deleteMutation = useMutation({
    mutationFn: ({ bucket, key }: { bucket: string; key: string }) =>
      s3Service.deleteObject(bucket, key),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['objects', bucketName, prefix] });
    },
  });

  return {
    objects: query.data ?? [],
    isLoading: query.isLoading,
    isError: query.isError,
    error: query.error,
    refetch: query.refetch,
    uploadObject: uploadMutation.mutateAsync,
    isUploading: uploadMutation.isPending,
    deleteObject: deleteMutation.mutateAsync,
    isDeleting: deleteMutation.isPending,
  };
}
