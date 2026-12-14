Feature: The countries there are

  The countries there are are the countries of the flags there are, each
  under its name. Every country has a flag, so a country is only ever made
  from a flag there is, and a name given for a code that no flag has is
  refused: it would be a country nobody could see the flag of.

  Every flag is a country's. England, Scotland and Wales play croquet as
  countries of their own, and are countries here, and so is Catalonia. There
  was a flag for the European Union, which is no country and which nobody
  plays croquet for, and it has been taken away rather than kept as the one
  flag that is not a country's.

  The names are written down once, in the code, one for each flag that is a
  country, worked out from its code: "au" is Australia, "im" is the Isle of
  Man. They are written rather than asked of the system the site runs on,
  which can name a country from its code, because what it answers changes
  with its version, and a country whose name changed under it would no longer
  be where a reader last found it. A list written down can leave a flag out
  by mistake, so the last rule holds the list to the flags: every flag there
  is is a country there is.

  Two names given for one code are refused: a country is known by its code,
  and there is no saying which of the two it is called.

  A country's regions can be written down again, as Spain's were, and a
  tournament recorded with one of the codes they had before still has to find
  a region. So a code a region was once known by is kept, given for the
  region it is now part of, and finds that region. It is not one of the
  country's regions, so it is never offered to choose.

  Each country's regions are given with it, by its code, and a country whose
  regions are not given is its own one region, as every country is that is
  not divided. Regions given for a code that no country has are refused, since
  there would be no country to find them in.

  The regions there are are written down once in the code, so that what was
  recorded with one still finds its region. They are the old site's list,
  but for Spain's (the rule about Spain says why). Regions are listed for 29
  countries, and every other country is its own one region. Three of the old
  site's codes are not the codes here: it called England "en", Scotland "sc"
  and Wales "wa", where their flags are named "england", "scotland" and
  "wales", and "sc" is the Seychelles. Those three are given under the codes here, so
  the Seychelles do not have Scotland's regions.

  A country is found by its code as a flag is found by its name, so "AU"
  finds Australia, and a code no country has finds nothing. The countries are
  in order of their names as a reader would look for them in a list, so the
  Åland Islands come among the countries beginning with A, not after Zimbabwe.

  A character that cannot be seen is written \u and four hexadecimal digits, and
  a line break \n.

  Rule: A country is made for each name, from its flag

    Scenario: A name given for a flag's code is a country
      Given the name "Australia" for "au"
      When the countries are made
      Then there is a country "au"

    Scenario: A country there is has its name
      Given the name "Australia" for "au"
      When the countries are made
      And the country "au" is found
      Then the country's name is "Australia"

    Scenario: A country there is has its flag
      Given the name "Australia" for "au"
      When the countries are made
      And the country "au" is found
      Then the country's flag is "au"

    Scenario: A flag given no name is not a country
      Given the name "Australia" for "au"
      When the countries are made
      Then there is no country "nz"

  Rule: A name that cannot be a country's is refused

    Scenario: A name for a code no flag has is refused
      Given the name "Atlantis" for "zz"
      When the countries are made
      Then it is refused for breaking "Countries.NoFlag"

    Scenario: Two names for one code are refused
      Given the name "Australia" for "au"
      And the name "Commonwealth of Australia" for "au"
      When the countries are made
      Then it is refused for breaking "Countries.SameCodeTwice"

    Scenario: A name that is missing is refused as a country's is
      Given the name "   " for "au"
      When the countries are made
      Then it is refused for breaking "Country.NameMissing"

  Rule: A country is found by its code

    Scenario: A country is found by a code in capitals
      Given the name "Australia" for "au"
      When the countries are made
      Then there is a country "AU"

    Scenario: A code no country has finds nothing
      Given the name "Australia" for "au"
      When the countries are made
      Then there is no country "zz"

  Rule: The countries are in order of their names, as a reader looks for them

    Scenario: The countries come in order of their names, whatever order they were given in
      Given the name "New Zealand" for "nz"
      And the name "Australia" for "au"
      And the name "Jersey" for "je"
      When the countries are made
      Then the first country is "au"
      And the second country is "je"
      And the third country is "nz"
      And there are no more countries

    Scenario: An accented letter comes among the letters it is an accent on
      Given the name "Albania" for "al"
      And the name "Åland Islands" for "ax"
      And the name "Zimbabwe" for "zw"
      When the countries are made
      Then the first country is "ax"
      And the second country is "al"
      And the third country is "zw"
      And there are no more countries

  Rule: A country's regions are given with it, by its code

    Scenario: A region given for a country's code is one of its regions
      Given the name "Australia" for "au"
      And the region "vic" called "Victoria" in "au"
      When the countries are made
      And the country "au" is found
      Then the country has a region "vic"

    Scenario: Every region given for a country's code is one of its regions
      Given the name "Australia" for "au"
      And the region "vic" called "Victoria" in "au"
      And the region "nsw" called "New South Wales" in "au"
      When the countries are made
      And the country "au" is found
      Then the country has a region "vic"
      And the country has a region "nsw"

    Scenario: Regions given for a code in capitals are that country's
      Given the name "Australia" for "au"
      And the region "vic" called "Victoria" in "AU"
      When the countries are made
      And the country "au" is found
      Then the country has a region "vic"

    Scenario: A country whose regions are not given is its own one region
      Given the name "New Zealand" for "nz"
      When the countries are made
      And the country "nz" is found
      Then the first region is "nz"
      And there are no more regions

    Scenario: Regions given for a code no country has are refused
      Given the name "Australia" for "au"
      And the region "auc" called "Auckland" in "nz"
      When the countries are made
      Then it is refused for breaking "Countries.RegionsForNoCountry"

  Rule: A code a region was once known by finds the region it is part of now

    A code once given is refused where it is still one of the country's
    regions, or is given twice, since there would be no saying which of the
    two it means, and where the region it is given for is not one of the
    country's, since it would find nothing.

    Scenario: A code once given finds the region it is part of now
      Given the name "Spain" for "es"
      And the region "and" called "Andalusia" in "es"
      And the code "sev" once given in "es" for the region "and"
      When the countries are made
      And the country "es" is found
      And the region "sev" is found
      Then the region's code is "and"

    Scenario: A code once given is not one of the country's regions
      Given the name "Spain" for "es"
      And the region "and" called "Andalusia" in "es"
      And the code "sev" once given in "es" for the region "and"
      When the countries are made
      And the country "es" is found
      Then the first region is "and"
      And there are no more regions

    Scenario: A code once given in capitals finds the region it is part of now
      Given the name "Spain" for "es"
      And the region "and" called "Andalusia" in "es"
      And the code "sev" once given in "es" for the region "and"
      When the countries are made
      And the country "es" is found
      And the region "SEV" is found
      Then the region's code is "and"

    Scenario: A code once given that is still one of the country's regions is refused
      Given the name "Spain" for "es"
      And the region "and" called "Andalusia" in "es"
      And the code "and" once given in "es" for the region "and"
      When the countries are made
      Then it is refused for breaking "Countries.FormerCodeStillARegion"

    Scenario: A code once given twice for one country is refused
      Given the name "Spain" for "es"
      And the region "and" called "Andalusia" in "es"
      And the region "ara" called "Aragon" in "es"
      And the code "hue" once given in "es" for the region "and"
      And the code "hue" once given in "es" for the region "ara"
      When the countries are made
      Then it is refused for breaking "Countries.FormerCodeGivenTwice"

    Scenario: A code once given for a region the country does not have is refused
      Given the name "Spain" for "es"
      And the region "and" called "Andalusia" in "es"
      And the code "bar" once given in "es" for the region "cat"
      When the countries are made
      Then it is refused for breaking "Countries.FormerCodeForNoRegion"

    Scenario: A code once given in a country there is not is refused
      Given the name "Spain" for "es"
      And the region "and" called "Andalusia" in "es"
      And the code "sev" once given in "zz" for the region "and"
      When the countries are made
      Then it is refused for breaking "Countries.RegionsForNoCountry"

  Rule: The countries there are come in one order, written down

    The order is the one an English collation puts the names in, written down
    once here, so that a change in how names are collated is found by a failing
    scenario and not by a reader.

    Scenario: The countries there are come in the order written down
      Given the countries there are
      Then the countries come in this order
        """
        af
        ax
        al
        dz
        as
        ad
        ao
        ai
        ag
        ar
        am
        aw
        au
        at
        az
        bs
        bh
        bd
        bb
        by
        be
        bz
        bj
        bm
        bt
        bo
        ba
        bw
        bv
        br
        io
        vg
        bn
        bg
        bf
        bi
        kh
        cm
        ca
        cv
        catalonia
        ky
        cf
        td
        cl
        cn
        cx
        cc
        co
        km
        ck
        cr
        ci
        hr
        cu
        cy
        cz
        cd
        dk
        dj
        dm
        do
        ec
        eg
        sv
        england
        gq
        er
        ee
        sz
        et
        fk
        fo
        fj
        fi
        fr
        gf
        pf
        tf
        ga
        gm
        ge
        de
        gh
        gi
        gr
        gl
        gd
        gp
        gu
        gt
        gn
        gw
        gy
        ht
        hm
        hn
        hk
        hu
        is
        in
        id
        ir
        iq
        ie
        im
        il
        it
        jm
        jp
        je
        jo
        kz
        ke
        ki
        kw
        kg
        la
        lv
        lb
        ls
        lr
        ly
        li
        lt
        lu
        mo
        mg
        mw
        my
        mv
        ml
        mt
        mh
        mq
        mr
        mu
        yt
        mx
        fm
        md
        mc
        mn
        me
        ms
        ma
        mz
        mm
        na
        nr
        np
        nl
        nc
        nz
        ni
        ne
        ng
        nu
        nf
        kp
        mk
        mp
        no
        om
        pk
        pw
        ps
        pa
        pg
        py
        pe
        ph
        pn
        pl
        pt
        pr
        qa
        cg
        re
        ro
        ru
        rw
        sh
        kn
        lc
        pm
        vc
        ws
        sm
        st
        sa
        scotland
        sn
        rs
        sc
        sl
        sg
        sk
        si
        sb
        so
        za
        gs
        kr
        es
        lk
        sd
        sr
        sj
        se
        ch
        sy
        tw
        tj
        tz
        th
        tl
        tg
        tk
        to
        tt
        tn
        tr
        tm
        tc
        tv
        ug
        ua
        ae
        gb
        us
        um
        vi
        uy
        uz
        vu
        va
        ve
        vn
        wales
        wf
        eh
        ye
        zm
        zw
        """

    Scenario: The regions of each country that has them come in the order written down
      Given the countries there are
      Then the regions of each country come in this order
        """
        ar: acoba, ba, cat, cha, chu, cór, cor, er, for, juj, lp, lr, men, mis, neu, rn, sal, sj, sl, sc, sf, sde, tdf, tuc
        au: act, nsw, nt, qld, sa, tas, vic, wa
        at: bur, car, la, sal, sty, tyr, ua, vie, vor
        be: ant, bru, ef, fb, hai, liè, lim, lux, nam, wb, wf
        ca: alb, bc, man, nb, nal, nt, ns, nun, ont, pei, que, sas, yuk
        cz: cbr, hkr, kvr, lr, mr, or, pr, pr01, pra, sbr, smr, únlr, vr, zr
        eg: ale, asw, asy, beh, bs, cai, dak, dam, fai, gha, giz, ism, kes, lux, mat, min, mon, nv, ns, ps, qal, qen, rs, sha, soh, ss, sue
        england: bed, ber, buc, cam, che, cob, col, cor, cd, cum, der, dev, dor, eroy, es, ess, glo, gl, gm, ham, her, her01, iow, ken, lan, lei, lin, mer, nor, ny, nor01, nor02, not, oxf, rut, shr, som, sy, sta, suf, sur, taw, war, wm, ws, wy, wil, wor
        fi: åla, cf, co, kai, kan, kym, lap, nk, no, ns, ost, pt, pir, sat, sk, so, ss, sf, uus
        fr: auv, bou, bri, cdl, cor, ge, hau, île, nor, nou, occ, pdll, pd
        de: bad, bav, ber, bra, bre, ham, hes, ls, mec, nr, rhi, saa, sax, sax01, sch, thu
        ir: alb, ard, bus, cab, ea, far, gil, gol, ham, hor, ila, isf, ker, ker01, khu, kab, kur, lor, mar, maz, nk, qaz, qom, rk, sem, sab, sk, teh, wa, yaz, zan
        ie: car, cav, cla, cor, don, dub, gal, ker, kil, kil01, lao, lei, lim, lon, lou, may, mea, mon, off, ros, sli, tip, wat, wes, wex, wic
        im: iom
        it: abr, av, apu, bas, cal, cam, emi, fg, laz, lig, lom, mar, mol, pie, sar, sic, ta, tus, umb, ven
        jp: aic, aki, aom, chi, ehi, fuk, fuk01, fuk02, gif, gun, hir, hok, hyo, iba, ish, iwa, kag, kag01, kan, koc, kum, kyo, mie, miy, miy01, nag, nag01, nar, nii, oit, oka, oki, osa, sag, sai, shi, shi01, shi02, toc, tok, tok01, tot, toy, wak, yam, yam01, yam02
        je: gro, sb, sc, sh, sj, sl, sm, sm01, so, sp, ss, tri
        lv: ām, am, am01, am02, bm, bm01, cm, dsc, dm, dm01, gm, jm, jsc, jm01, jsc01, ķm, km, km01, lsc, lm, lm01, lm02, mm, mm01, om, om01, pm, rsc, rm, rsc01, rm01, sm, sm01, sm02, sm03, sm04, tm, tm01, vm, vm01, vm02, vsc, vm03
        nl: dre, fle, fri, gel, gro, lim, nb, nh, ove, sh, utr, zee
        nz: auc, bop, can, cd, cm, gis, hb, man, mar, mnw, nel, nor, ota, sc, sou, tar, tas, tv, wai, wel, wc
        no: agd, ake, bus, fin, inn, mor, nor, osl, øst, rog, tel, tro, trø, ves, ves01
        pt: ave, azo, bej, bra, bra01, cb, coi, évo, far, gua, lei, lis, mad, por, por01, san, set, vdc, vr, vis
        scotland: ac, abe, ang, aab, coe, cla, dag, dc, ea, ed, el, er, fal, fif, gc, hig, inv, mid, mor, nhswi, na, nl, oi, pak, ren, sb, si, sa, sl, sti, wd, wl
        za: ec, fs, gau, kwa, lim, mpu, nw, nc, wc
        es: and, ara, ast, bi, bc, ci, can, cal, clm, cat, ceu, ext, gal, lr, mad, mel, mur, nav, val
        se: ble, dal, gäv, got, hal, jäm, jön, kal, kro, nor, öre, öst, skå, söd, sto, upp, vär, väs, väs01, väs02, vg
        ch: aar, aa, ai, bas, bas01, ber, fri, gen, gla, gra, jur, luc, neu, nid, obw, sch, sch01, sol, sg, thu, tic, uri, val, vau, zug, zür
        us: ala, ala01, ari, ark, cal, col, con, del, flo, geo, haw, ida, ill, ind, iow, kan, ken, lou, mai, mar, mas, mic, min, mis, mis01, mon, neb, nev, nh, nj, nm, ny, nc, nd, ohi, okl, ore, pen, ri, sc, sd, ten, tex, uta, ver, vir, was, wv, wis, wyo
        wales: bg, bri, cae, car, car01, cer, con, den, fli, gwy, ioa, mt, mon, npt, new, pem, pow, rct, swa, tor, vog, wre
        """

  Rule: The countries there are are the flags there are

    Scenario: Every flag there is is a country there is
      Given the countries there are
      Then every flag there is is one of them

    Scenario Outline: A country there is is called by the name worked out from its code
      Given the countries there are
      When the country "<code>" is found
      Then the country's name is "<name>"

      Examples:
        | code    | name           |
        | au      | Australia      |
        | nz      | New Zealand    |
        | gb      | United Kingdom |
        | us      | United States  |
        | england | England        |
        | im      | Isle of Man    |
        | je      | Jersey         |

  Rule: The regions there are are the ones written down

    Scenario Outline: A country there is has the region written down for it
      Given the countries there are
      When the country "<country>" is found
      And the region "<region>" is found
      Then the region's name is "<name>"

      Examples:
        | country  | region | name                  |
        | au       | vic    | Victoria              |
        | nz       | auc    | Auckland              |
        | ar       | cór    | Córdoba               |
        | cz       | únlr   | Ústí nad Labem Region |
        | im       | iom    | Isle of Man           |
        | england  | ken    | Kent                  |
        | scotland | fif    | Fife                  |
        | wales    | car    | Cardiff               |

    Scenario: A country with no regions written down is its own one region
      Given the countries there are
      When the country "fj" is found
      Then the first region is "fj"
      And there are no more regions

    Scenario: The Seychelles do not have Scotland's regions
      Given the countries there are
      When the country "sc" is found
      Then the first region is "sc"
      And there are no more regions

    Scenario: Every country there is has at least one region
      Given the countries there are
      Then every one of them has at least one region

  Rule: New Zealand has the regions its national tournaments are split into

    New Zealand's national tournaments are played by teams of the croquet
    regions, which are not its provinces: the Marlborough, Nelson and West
    Coast region is one team where the provinces are three. They are added to
    the provinces, since a tournament recorded in a province still has to find
    it. Northland is both a province and a croquet region, so it is listed
    once.

    Scenario Outline: New Zealand has the croquet region
      Given the countries there are
      When the country "nz" is found
      And the region "<region>" is found
      Then the region's name is "<name>"

      Examples:
        | region | name                          |
        | cd     | Central Districts             |
        | cm     | Counties Manukau              |
        | mnw    | Marlborough Nelson West Coast |
        | sc     | South Canterbury              |
        | tv     | Thames Valley                 |

    Scenario Outline: New Zealand keeps the provinces it was given
      Given the countries there are
      When the country "nz" is found
      And the region "<region>" is found
      Then the region's name is "<name>"

      Examples:
        | region | name        |
        | mar    | Marlborough |
        | nel    | Nelson      |
        | wc     | West Coast  |

    Scenario: Northland is listed once
      Given the countries there are
      When the country "nz" is found
      Then the country has one region named "Northland"

  Rule: Spain's regions are its autonomous communities

    Spain was listed by its fifty provinces, as the old site listed it. Its
    croquet is organised by its autonomous communities, and the Spanish clubs
    are listed by them, so Spain's regions are its seventeen communities and
    its two autonomous cities, Ceuta and Melilla, in place of the provinces.
    New Zealand's provinces were kept beside its croquet regions, but Spain's
    are not: a tournament in Seville would then be in another region from one
    in Andalusia, and a list narrowed to Andalusia would leave it out.

    Every province is wholly in one community, so a tournament recorded in a
    province is in its community, and each province's code is kept as a code
    once given for its community. A community that is one province keeps that
    province's code, as Madrid keeps "mad", and so does Valencia, named for the
    province of Valencia that is in it; the others are given codes as the old
    site made them, from their names, and none is a code a province had.

    The names are English, as every region's is where there is an English
    name (`region.feature`), and short, as Spanish players call them: Madrid
    for the Community of Madrid. Catalonia is a region of Spain as well as a
    country here, since a Catalan team still plays under its own flag.

    Scenario Outline: Spain has the autonomous community
      Given the countries there are
      When the country "es" is found
      And the region "<region>" is found
      Then the region's name is "<name>"

      Examples:
        | region | name               |
        | and    | Andalusia          |
        | ara    | Aragon             |
        | ast    | Asturias           |
        | bi     | Balearic Islands   |
        | bc     | Basque Country     |
        | ci     | Canary Islands     |
        | can    | Cantabria          |
        | cal    | Castile and Leon   |
        | clm    | Castilla–La Mancha |
        | cat    | Catalonia          |
        | ceu    | Ceuta              |
        | ext    | Extremadura        |
        | gal    | Galicia            |
        | lr     | La Rioja           |
        | mad    | Madrid             |
        | mel    | Melilla            |
        | mur    | Murcia             |
        | nav    | Navarre            |
        | val    | Valencia           |

    Scenario Outline: A province of Spain finds the community it is in
      Given the countries there are
      When the country "es" is found
      And the region "<province>" is found
      Then the region's code is "<community>"

      Examples:
        | province | community |
        | ac       | gal       |
        | ála      | bc        |
        | alb      | clm       |
        | ali      | val       |
        | alm      | and       |
        | ast      | ast       |
        | ávi      | cal       |
        | bad      | ext       |
        | bi       | bi        |
        | bar      | cat       |
        | bis      | bc        |
        | bur      | cal       |
        | các      | ext       |
        | cád      | and       |
        | can      | can       |
        | cas      | val       |
        | cr       | clm       |
        | cór      | and       |
        | cue      | clm       |
        | gip      | bc        |
        | gir      | cat       |
        | gra      | and       |
        | gua      | clm       |
        | hue      | and       |
        | hue01    | ara       |
        | jaé      | and       |
        | lr       | lr        |
        | lp       | ci        |
        | leó      | cal       |
        | lle      | cat       |
        | lug      | gal       |
        | mad      | mad       |
        | mál      | and       |
        | mur      | mur       |
        | nav      | nav       |
        | our      | gal       |
        | pal      | cal       |
        | pon      | gal       |
        | sal      | cal       |
        | scdt     | ci        |
        | seg      | cal       |
        | sev      | and       |
        | sor      | cal       |
        | tar      | cat       |
        | ter      | ara       |
        | tol      | clm       |
        | val      | val       |
        | val01    | cal       |
        | zam      | cal       |
        | zar      | ara       |

    Scenario: A province of Spain is not one of its regions
      Given the countries there are
      When the country "es" is found
      Then the country has no region named "Seville"

    Scenario: A community named as a province was is one of Spain's regions once
      Given the countries there are
      When the country "es" is found
      Then the country has one region named "Valencia"

    Scenario: Catalonia is still a country
      Given the countries there are
      Then there is a country "catalonia"
