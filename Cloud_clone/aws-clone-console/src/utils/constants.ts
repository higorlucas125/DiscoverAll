export const APP_NAME = 'AWS Clone';

export const NAV_ITEMS = [
  { label: 'Dashboard', path: '/dashboard', icon: '☰' },
  { label: 'IAM', path: '/iam/profile', icon: '🔑' },
  { label: 'EC2', path: '/ec2', icon: '🖥' },
  { label: 'ECS', path: '/ecs', icon: '🐳' },
  { label: 'API Gateway', path: '/api-gateway', icon: '🔄' },
  { label: 'ELB', path: '/elb', icon: '⚖️' },
  { label: 'S3', path: '/s3/buckets', icon: '🪣' },
  { label: 'CloudWatch', path: '/cloudwatch', icon: '📊' },
] as const;

export const SERVICE_COLORS: Record<string, string> = {
  iam: 'bg-orange-500',
  ec2: 'bg-green-500',
  ecs: 'bg-blue-500',
  'api-gateway': 'bg-purple-500',
  elb: 'bg-yellow-500',
  s3: 'bg-red-500',
  cloudwatch: 'bg-indigo-500',
} as const;
