#import "@local/typewriter-chicago:1.0.0": chicago, illustration

#show: chicago.with(
  title: [Titel van je essay],
  subtitle: [Een ondertitel, als je die wilt],
  author: [Je naam],
  student-number: [s1234567],
  // Schrijf je in het Engels? Voeg dan toe: lang: "en"
)

= Inleiding

Begin hier met schrijven. Een verwijzing bestaat uit de naam van de bron in
`references.bib` en eventueel de pagina's @pollan[99-100].

Verwijs je daarna weer naar dezelfde bron, dan komt er vanzelf _ibid._ te
staan @pollan[104]. Je kunt de auteur ook in de zin noemen: volgens
#cite(<kossinets>, form: "prose", supplement: [411]) zoeken mensen elkaar op.

= Citaten en illustraties

Een kort citaat staat in de zin: #quote[zo ziet dat eruit]. Een lang citaat
krijgt een eigen blok:

#quote(block: true)[
  Zet hier een citaat van meer dan een paar regels.
]

Naar @maaltijden verwijs je met de naam die erachter staat.

#illustration(
  table(
    columns: 2,
    [Maaltijd], [Aantal],
    [Ontbijt], [12],
    [Lunch], [8],
  ),
  title: [Aantal maaltijden per dag],
  source: [@pollan[99]],
) <maaltijden>

#bibliography(read("references.bib", encoding: none))
