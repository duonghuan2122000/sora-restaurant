import type { CustomerMenu } from '@/lib/customerMenu'

/** Menu mẫu dùng chung cho test. */
export const fakeCustomerMenu: CustomerMenu = {
  categories: [
    {
      id: 1,
      name: 'Khai vị',
      items: [
        {
          id: 101,
          category_id: 1,
          name: 'Gỏi cuốn tôm thịt',
          price: 45000,
          compare_price: null,
          station: 'quay',
          sold_out: false,
          description: 'Tôm, thịt, rau sống cuốn bánh tráng, chấm tương.',
          labels: ['Bán chạy'],
        },
        {
          id: 102,
          category_id: 1,
          name: 'Chả giò',
          price: 55000,
          compare_price: 65000,
          station: 'bep',
          sold_out: true,
        },
      ],
    },
    {
      id: 2,
      name: 'Món chính',
      items: [
        {
          id: 201,
          category_id: 2,
          name: 'Bún bò Huế',
          price: 59000,
          compare_price: null,
          station: 'bep',
          sold_out: false,
          labels: ['Cay', 'Món mới'],
          option_groups: [
            {
              id: 1,
              name: 'Size',
              min_select: 1,
              max_select: 1,
              options: [
                { id: 1, name: 'Nhỏ', price_delta: 0 },
                { id: 2, name: 'Lớn', price_delta: 10000 },
              ],
            },
            {
              id: 2,
              name: 'Thêm',
              min_select: 0,
              max_select: 2,
              options: [
                { id: 11, name: 'Thêm giò', price_delta: 10000 },
                { id: 12, name: 'Thêm chả', price_delta: 8000 },
              ],
            },
          ],
        },
        {
          id: 202,
          category_id: 2,
          name: 'Cơm sườn nướng',
          price: 65000,
          compare_price: 75000,
          station: 'bep',
          sold_out: false,
        },
      ],
    },
  ],
}
