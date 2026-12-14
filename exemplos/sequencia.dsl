# Prancha 02 — sequência
tipo: sequencia
titulo: Pedido na mesa de desenho
ator Cliente "Cliente"
ator Mesa "Diagramador"
ator Arquivo "Arquivo SVG"
Cliente -> Mesa : texto da DSL
Mesa -> Mesa : conferir a sintaxe
Mesa -> Arquivo : gravar a prancha
Arquivo --> Mesa : gravado
Mesa --> Cliente : SVG pronto
nota Mesa : tudo local, sem nuvem
