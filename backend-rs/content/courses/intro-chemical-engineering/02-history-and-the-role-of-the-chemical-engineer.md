# History and the role of the chemical engineer

Chemical engineering emerged when industry needed people who could take a
**bench reaction** and make it work at the scale of tonnes per day. In
the late 1800s, factories making soda ash, sulfuric acid and dyes were
run by chemists and mechanical engineers working separately. The new
profession bridged them: someone who understood **both** the chemistry
and the equipment. The first dedicated program opened at MIT in 1888, and
in 1908 the **AIChE** (American Institute of Chemical Engineers) was
founded.

The defining intellectual move came in 1915, when Arthur D. Little named
the **unit operations** idea: any process, however different its
chemistry, is built from a small set of reusable physical steps -
distillation, filtration, heat exchange, and so on. That insight is what
makes chemical engineering a general discipline rather than a catalogue of
recipes.

What the role covers today:

- **Design** - size the reactors, columns and exchangers; choose
  materials and operating conditions.
- **Operations** - keep a running plant safe, on-spec and efficient.
- **Scale-up** - move a process from lab to pilot plant to full scale,
  where heat, mass transfer and mixing behave very differently.
- **Optimization** - squeeze more yield, less energy and less waste from
  an existing process.

The core skill is the **balance**: track mass and energy through a
process. Nothing is created or destroyed, so what goes in must come out or
accumulate. A steady-state overall mass balance is simply:

```text
mass in  =  mass out
(no accumulation at steady state)

Example: a mixer receives 100 kg/h of water and 25 kg/h of salt.
Product stream = 100 + 25 = 125 kg/h, at 25/125 = 0.20 mass fraction salt.
```

```mermaid
graph LR
    CHEM["Bench chemistry"] --> ENG["Chemical engineer"]
    EQUIP["Process equipment"] --> ENG
    ENG --> DESIGN["Design"]
    ENG --> OPS["Operate"]
    ENG --> SCALE["Scale up"]
    ENG --> OPT["Optimize"]
```

Remember: the chemical engineer is the person who makes chemistry work
at scale - and the mass and energy balance is the tool they never put
down.
