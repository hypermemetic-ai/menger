## Firing log

Read the **temperature** before opening the kiln. See BAC-1.

- [ ] Record the reading

| Cone | Heat |
| --- | --- |
| Six | Steady |

```js
const cone = 6;
```

```mermaid
flowchart LR
Clay --> Kiln
```

![Layout review](media:418e415f9ed864126679492739b6106b95c0d9b03cafc95036b3fee82538165c)

[Film](media:517f50d8c2079f5e270ec89b40127140b9d171c2a8c46c7901222a7003eff9f2)

[Voice](media:dd9165ab3909873fc83f23fb627ce58f8ad2623d8847dbfcecb8df034ac46131)

[Print](media:b1ab38adeb07e0643e4a8d2e93c9983d12e4e12503b54b9b659bdfab46e47d21)

[Log](media:4a997e4d2aaeb9649e9ffe446bdd73e3b8fab31a3be0609c1d2c2f4981bf9ae8)

<m-mockup label="Kiln mockup" width="800" height="220">
<h1>Mockup controls</h1>
</m-mockup>

```page width="550" height="160"
<h1>Kiln page</h1>
```

```html width="550" height="160"
<h2>Fenced HTML</h2>
```

<m-live route="#/board" label="Firing board"></m-live>

<m-input kind="choice"><m-question>Pick glaze?</m-question><m-option name="Blue">Blue</m-option></m-input>

<m-decision id="decide"><m-question>Which cone?</m-question><m-option name="Six" value="six">Six</m-option></m-decision>

<m-input id="many" kind="multi"><m-question>Which checks?</m-question><m-choice value="dry">Dry</m-choice></m-input>

<m-input id="words" kind="text"><m-question>Any remarks?</m-question></m-input>

<m-summary label="Kiln summary">Kiln summary</m-summary>

<m-cases label="Kiln cases">Kiln cases</m-cases>

<m-beat label="Kiln beat">Kiln beat</m-beat>

<m-status label="Kiln status">Kiln status</m-status>

<m-diagram label="Kiln diagram">Kiln diagram</m-diagram>

<m-results label="Kiln results">Kiln results</m-results>

<m-walk label="Kiln walk">Kiln walk</m-walk>

<m-code label="Kiln code">Kiln code</m-code>

<m-compare label="Kiln compare">Kiln compare</m-compare>

<m-callout label="Kiln callout">Kiln callout</m-callout>

<m-acceptance label="Kiln acceptance">Kiln acceptance</m-acceptance>

<m-cards label="Kiln cards">Kiln cards</m-cards>

<m-card label="Kiln card">Kiln card</m-card>

<m-dag label="Kiln dag">Kiln dag</m-dag>

<m-provides label="Kiln provides">Kiln provides</m-provides>

<m-consumes label="Kiln consumes">Kiln consumes</m-consumes>

<m-field name="Review" value="6">Kiln field</m-field>

<m-answer name="Review" value="6">Kiln answer</m-answer>

<m-recommendation name="Review" value="6">Kiln recommendation</m-recommendation>

<m-option name="Review" value="6">Kiln option</m-option>

<m-choice name="Review" value="6">Kiln choice</m-choice>

<m-step name="Review" value="6">Kiln step</m-step>

<m-stat name="Review" value="6">Kiln stat</m-stat>

<m-ticket name="Review" value="6">Kiln ticket</m-ticket>

<m-badge name="Review" value="6">Kiln badge</m-badge>

<m-cite name="Review" value="6">Kiln cite</m-cite>

<m-commit name="Review" value="6">Kiln commit</m-commit>

<m-chip name="Review" value="6">Kiln chip</m-chip>

<m-details summary="Firing details">Folded words</m-details>

<unknown-kiln>Pottery sample</unknown-kiln>

<spec-outline>
## Tasks

- [ ] Check cones
</spec-outline>

<tweet-writer>
The cone is ready.
</tweet-writer>

End of firing.