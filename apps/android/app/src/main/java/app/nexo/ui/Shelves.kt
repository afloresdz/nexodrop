package app.nexo.ui

/** Los aspectos que se pueden elegir, como en el escritorio (`lib/art.ts`). Dibujos propios inspirados en cada familia, sin logotipos. */
val DEVICES = listOf(
    Shelf(
        "Portátiles",
        "macbook-pro" to "MacBook Pro", "macbook-pro-negro" to "MacBook Pro negro", "macbook-air" to "MacBook Air", "macbook-air-noche" to "MacBook Air azul",
        "thinkpad" to "ThinkPad", "lenovo-yoga" to "Yoga", "lenovo-legion" to "Legion", "dell-xps" to "Dell XPS",
        "dell" to "Dell Latitude", "alienware" to "Alienware", "asus-zenbook" to "Zenbook", "asus-vivobook" to "Vivobook",
        "asus-rog" to "ROG", "surface-laptop" to "Surface Laptop", "hp-spectre" to "HP Spectre", "hp" to "HP",
        "razer-blade" to "Razer Blade", "galaxy-book" to "Galaxy Book", "lg-gram" to "LG gram", "gaming" to "Gaming",
        "laptop" to "Portátil",
    ),
    Shelf(
        "Torres",
        "torre-pecera" to "Pecera", "torre-pecera-blanca" to "Pecera blanca", "torre-malla" to "Malla RGB", "torre-madera" to "Madera",
        "torre-madera-blanca" to "Madera blanca", "torre-cubo" to "Mini-ITX", "torre-alien" to "Alienware Aurora", "torre-sobria" to "Sobria",
    ),
    Shelf(
        "Sobremesa",
        "imac" to "iMac", "mac-mini" to "Mac mini", "mac-studio" to "Mac Studio", "mini-pc" to "Mini PC",
        "todo-en-uno" to "Todo en uno", "desktop" to "Monitor", "steam-deck" to "Steam Deck", "rog-ally" to "ROG Ally",
    ),
    Shelf(
        "Móviles",
        "iphone-17-pro" to "iPhone 17 Pro", "iphone-pro" to "iPhone Pro", "iphone" to "iPhone 16 y 17", "iphone-air" to "iPhone Air",
        "iphone-notch" to "iPhone 12 a 15", "iphone-se" to "iPhone SE", "galaxy-ultra" to "Galaxy Ultra", "galaxy-s" to "Galaxy S",
        "galaxy-flip" to "Galaxy Z Flip", "galaxy-fold" to "Galaxy Z Fold", "pixel" to "Pixel 9 y 10", "pixel-visor" to "Pixel 6 a 8",
        "xiaomi-ultra" to "Xiaomi Ultra", "xiaomi" to "Xiaomi", "oneplus" to "OnePlus", "nothing" to "Nothing Phone",
        "motorola" to "Motorola", "xperia" to "Xperia", "phone-ios" to "iPhone blanco", "phone-android" to "Móvil Android",
    ),
    Shelf(
        "Tabletas",
        "ipad-pro" to "iPad Pro", "galaxy-tab" to "Galaxy Tab", "surface-pro" to "Surface Pro", "tablet" to "Tableta",
    ),
)

val HEADSETS = listOf(
    Shelf(
        "De diadema",
        "airpods-max" to "AirPods Max", "airpods-max-noche" to "AirPods Max azules", "sony-xm" to "Sony WH-1000XM", "sony-xm-plata" to "Sony WH plata",
        "bose-qc" to "Bose QuietComfort", "beats" to "Beats", "sennheiser" to "Sennheiser Momentum", "marshall" to "Marshall",
        "jbl" to "JBL", "nothing-headphone" to "Nothing Headphone", "headset-gaming" to "Gaming con micro", "headphones" to "Cascos",
    ),
    Shelf(
        "De botón",
        "airpods-pro" to "AirPods Pro", "airpods" to "AirPods", "galaxy-buds" to "Galaxy Buds", "pixel-buds" to "Pixel Buds",
        "sony-wf" to "Sony WF-1000XM", "bose-buds" to "Bose Earbuds", "beats-buds" to "Beats Buds", "nothing-ear" to "Nothing Ear",
        "jbl-buds" to "JBL", "earbuds" to "Auriculares",
    ),
)
