import type { FormRoute } from '@/routes';

const update = {
    form: (): FormRoute => ({ action: '/settings/profile', method: 'patch' }),
};

const destroy = {
    form: (): FormRoute => ({ action: '/settings/profile', method: 'delete' }),
};

export default { update, destroy };
