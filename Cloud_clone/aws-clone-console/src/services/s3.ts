import api from './api';
import type { BucketResponse, ObjectSummary, ObjectResponse, BucketListResponse, ObjectListResponse, CreateBucketRequest } from '../types/s3';

export const s3Service = {
  listBuckets: async (): Promise<BucketResponse[]> => {
    const response = await api.get<BucketListResponse>('/s3/buckets');
    return response.data.buckets || [];
  },

  createBucket: async (data: CreateBucketRequest): Promise<BucketResponse> => {
    const response = await api.post<BucketResponse>('/s3/buckets', data);
    return response.data;
  },

  listObjects: async (bucketName: string, prefix?: string): Promise<ObjectSummary[]> => {
    const params = prefix ? { prefix } : {};
    const response = await api.get<ObjectListResponse>(`/s3/buckets/${bucketName}/objects`, { params });
    return response.data.objects || [];
  },

  uploadObject: async (bucketName: string, file: File): Promise<{ key: string; etag: string }> => {
    const formData = new FormData();
    formData.append('file', file);
    const response = await api.put<ObjectResponse>(`/s3/buckets/${bucketName}/objects/${file.name}`, formData, {
      headers: { 'Content-Type': 'multipart/form-data' },
    });
    return { key: response.data.key, etag: response.data.etag };
  },

  deleteObject: async (bucketName: string, key: string): Promise<void> => {
    await api.delete(`/s3/buckets/${bucketName}/objects/${encodeURIComponent(key)}`);
  },

  getDownloadUrl: (bucketName: string, key: string): string => {
    return `${import.meta.env.VITE_API_GATEWAY_URL || '/api/v1'}/s3/buckets/${bucketName}/objects/${encodeURIComponent(key)}`;
  },
};
