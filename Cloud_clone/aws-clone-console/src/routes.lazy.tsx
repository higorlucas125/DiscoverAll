import { lazy, Suspense } from 'react';
import { Loading } from './components/common/Loading';

export const LazyLoginPage = lazy(() => import('./pages/LoginPage').then((m) => ({ default: m.LoginPage })));
export const LazyDashboardPage = lazy(() => import('./pages/DashboardPage').then((m) => ({ default: m.DashboardPage })));
export const LazyUsersPage = lazy(() => import('./pages/iam/UsersPage').then((m) => ({ default: m.UsersPage })));
export const LazyProfilePage = lazy(() => import('./pages/iam/ProfilePage').then((m) => ({ default: m.ProfilePage })));
export const LazyBucketsPage = lazy(() => import('./pages/s3/BucketsPage').then((m) => ({ default: m.BucketsPage })));
export const LazyBucketDetailPage = lazy(() => import('./pages/s3/BucketDetailPage').then((m) => ({ default: m.BucketDetailPage })));
export const LazyInstancesPage = lazy(() => import('./pages/ec2/InstancesPage').then((m) => ({ default: m.InstancesPage })));
export const LazyClustersPage = lazy(() => import('./pages/ecs/ClustersPage').then((m) => ({ default: m.ClustersPage })));
export const LazyApiGatewayPage = lazy(() => import('./pages/api-gateway/ApiGatewayPage').then((m) => ({ default: m.ApiGatewayPage })));
export const LazyLoadBalancersPage = lazy(() => import('./pages/elb/LoadBalancersPage').then((m) => ({ default: m.LoadBalancersPage })));
export const LazyCloudWatchPage = lazy(() => import('./pages/cloudwatch/CloudWatchPage').then((m) => ({ default: m.CloudWatchPage })));

export function SuspenseWrapper({ children }: { children: React.ReactNode }) {
  return <Suspense fallback={<Loading fullPage message="Loading page..." />}>{children}</Suspense>;
}
