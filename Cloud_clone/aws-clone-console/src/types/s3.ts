export interface BucketResponse {
  name: string;
  owner_id: string;
  owner_email: string;
  created_at: string;
  updated_at: string;
  object_count: number;
}

export interface ObjectSummary {
  key: string;
  content_type: string;
  content_length: number;
  etag: string;
  last_modified: string;
  owner_id: string;
}

export interface BucketListResponse {
  buckets: BucketResponse[];
  total: number;
}

export interface ObjectListResponse {
  objects: ObjectSummary[];
  prefix?: string;
  total: number;
}

export interface ObjectResponse {
  id: string;
  key: string;
  bucket_name: string;
  content_type: string;
  content_length: number;
  etag: string;
  last_modified: string;
  owner_id: string;
  body?: string;
}

export interface CreateBucketRequest {
  name: string;
}

export interface UploadObjectResponse {
  key: string;
  etag: string;
  url?: string;
}
