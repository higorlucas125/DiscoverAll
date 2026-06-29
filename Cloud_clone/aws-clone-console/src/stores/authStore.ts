import { create } from 'zustand';
import type { UserResponse } from '../types/auth';

interface AuthStore {
  token: string | null;
  user: UserResponse | null;
  isAuthenticated: boolean;
  login: (token: string, user: UserResponse) => void;
  logout: () => void;
  setUser: (user: UserResponse) => void;
}

const storedToken = localStorage.getItem('aws_clone_token');
const storedUser = localStorage.getItem('aws_clone_user');
const parsedUser: UserResponse | null = storedUser ? JSON.parse(storedUser) : null;

export const useAuthStore = create<AuthStore>((set) => ({
  token: storedToken,
  user: parsedUser,
  isAuthenticated: !!storedToken && !!parsedUser,
  login: (token: string, user: UserResponse) => {
    localStorage.setItem('aws_clone_token', token);
    localStorage.setItem('aws_clone_user', JSON.stringify(user));
    set({ token, user, isAuthenticated: true });
  },
  logout: () => {
    localStorage.removeItem('aws_clone_token');
    localStorage.removeItem('aws_clone_user');
    set({ token: null, user: null, isAuthenticated: false });
  },
  setUser: (user: UserResponse) => {
    localStorage.setItem('aws_clone_user', JSON.stringify(user));
    set({ user });
  },
}));
