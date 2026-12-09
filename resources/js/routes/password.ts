import type { FormRoute } from '@/routes';

export const request = () => '/forgot-password';

export const email = {
    form: (): FormRoute => ({ action: '/forgot-password', method: 'post' }),
};

export const update = {
    form: (): FormRoute => ({ action: '/reset-password', method: 'post' }),
};
