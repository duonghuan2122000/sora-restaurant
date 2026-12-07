/** Hình dạng JSON menu khách theo hợp đồng E-11 (`GET /api/customer/sessions/{token}/menu`). */
export interface MenuItem {
  id: number
  category_id: number
  name: string
  price: number
  compare_price: number | null
  station: string
  sold_out: boolean
}

export interface MenuCategory {
  id: number
  name: string
  items: MenuItem[]
}

export interface CustomerMenu {
  categories: MenuCategory[]
}

/** Dữ liệu giả dùng chung cho các màn hình menu khách trong lúc chưa nối API thật (F-05…F-12). */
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
