// rules: BadControlBracesIndent BadDeclarationBracesIndent BadExpressionBracesIndent BadIndent BadNamespaceBracesIndent BadPreprocessorIndent BadSwitchBracesIndent MissingIndent TabsAndSpacesMismatch WrongIndentSize
namespace G9
{
    public class C
    {
        public unsafe object X0()
        {
            if (a == 1
                || b == 1) {
                a++;
            }
            return null;
        }

        public unsafe object X1()
        {
            if (a == 1 ||
                b == 1) {
                a++;
            }
            return null;
        }

        public unsafe object X2()
        {
            if (!M(a) || !M(b)
                || !M(b)) { //~ WrongIndentSize
                a++;
            }
            return null;
        }

        public unsafe object X3()
        {
            if (!M(a) || !M(b)
                || !M(b)) //~ WrongIndentSize
            {
                a++;
            }
            return null;
        }

        public unsafe object X4()
        {
            if (!M(a)
                || !M(b))
            {
                a++;
            }
            return null;
        }

        public unsafe object X5()
        {
            if (M(a) || M(b)
                || M(b)) //~ WrongIndentSize
            {
                a++;
            }
            return null;
        }

        public unsafe object X6()
        {
            if (M(a)
                && a == 1) {
                a++;
            }
            return null;
        }

        public unsafe object X7()
        {
            while (M(a) ||
                   M(b)) {
                a++;
            }
            return null;
        }

        public unsafe object X8()
        {
            foreach (var x in M(a,
                         b)) {
                a++;
            }
            return null;
        }

        public unsafe object X9()
        {
            var x = E.A | E.B
                | E.C; //~ WrongIndentSize
            return null;
        }

        public unsafe object X10()
        {
            var x = E.A | E.B
                    | E.C; //~ WrongIndentSize
            return null;
        }

        public unsafe object X11()
        {
            var x = E.A |
                    E.C;
            return null;
        }

        public unsafe object X12()
        {
            var x = M(a, E.A |
                E.C); //~ WrongIndentSize
            return null;
        }

        public unsafe object X13()
        {
            var x = M(a, a |
                b); //~ WrongIndentSize
            return null;
        }

        public unsafe object X14()
        {
            var x = a ==
                b; //~ WrongIndentSize
            return null;
        }

        public unsafe object X15()
        {
            var x = a !=
                b; //~ WrongIndentSize
            return null;
        }

        public unsafe object X16()
        {
            var x = a + b !=
                b; //~ WrongIndentSize
            return null;
        }

        public unsafe object X17()
        {
            var x = M(a,
                b) != M(
                a);
            return null;
        }

        public unsafe object X18()
        {
            var x = o.M(a,
                b) //~ WrongIndentSize
                .Length != 2;
            return null;
        }

        public unsafe object X19()
        {
            var x = o.M(a,
                b) //~ WrongIndentSize
                .Length;
            return null;
        }

        public unsafe object X20()
        {
            var x = a ==
                    b;
            return null;
        }

        public unsafe object X21()
        {
            var x = a + M(a,
                b);
            return null;
        }

        public unsafe object X22()
        {
            var x = a +
                    M(a,
                        b);
            return null;
        }

        public unsafe object X23()
        {
            var x = a + b *
                c;
            return null;
        }

        public unsafe object X24()
        {
            var x = a + b *
                    c; //~ WrongIndentSize
            return null;
        }

        public unsafe object X25()
        {
            var x = a || b &&
                c;
            return null;
        }

        public unsafe object X26()
        {
            var x = a || b &&
                         c; //~ WrongIndentSize
            return null;
        }

        public unsafe object X27()
        {
            var x = a || b &&
                    c; //~ WrongIndentSize
            return null;
        }

        public unsafe object X28()
        {
            var x = [
                a,
                b
            ];
            return null;
        }

        public unsafe object X29()
        {
            List<int> x =
            [
                a,
                b
            ];
            return null;
        }

        public unsafe object X31()
        {
            M(a, [
                a,
                b
            ]);
            return null;
        }

        public unsafe object X32()
        {
            M(a, x =>
            {
                a++;
            }, b);
            return null;
        }

        public unsafe object X33()
        {
            M(a,
                x =>
                {
                    a++;
                });
            return null;
        }

        public unsafe object X34()
        {
            M(a,
                x => {
                    a++;
                });
            return null;
        }

        public unsafe object X35()
        {
            M(
                new A
                {
                    B = 1
                });
            return null;
        }

        public unsafe object X36()
        {
            return M(a)
                ? new A
                {
                    B = 1
                }
                : new A
                {
                    B = 2
                };
            return null;
        }

        public unsafe object X37()
        {
            var x = a switch
            {
                1 => M(
                    a),
                2 => new A
                {
                    B = 1
                },
                _ => a switch
                {
                    1 => 1
                }
            };
            return null;
        }

        public unsafe object X38()
        {
            return from i in l
                   where i == 1 //~ WrongIndentSize
                   select i;
            return null;
        }

        public unsafe object X39()
        {
            return from i in l
                where i == 1
                orderby i,
                    i
                join k in l on i equals k into g
                from z in g
                group z by z into h
                select h;
            return null;
        }

        public unsafe object X42()
        {
            if (a == 1) { }
            // c
            else { }
            return null;
        }

        public unsafe object X43()
        {
            try { }
            finally
            {
                a++;
            }
            return null;
        }

        public unsafe object X44()
        {
            if (a == 1) a++;
            else if (a == 2) a++;
            else
                a++;
            return null;
        }

        public unsafe object X45()
        {
            using (a)
            using (b)
                a++;
            return null;
        }

        public unsafe object X46()
        {
            foreach (var x in l)
                foreach (var y in l) //~ BadIndent
                    a++;
            return null;
        }

        public unsafe object X47()
        {
            using (a)
                using (b) //~ BadIndent
                    a++;
            return null;
        }

        public unsafe object X50()
        {
            object[] x = { a,
                b };
            return null;
        }

        public unsafe object X51()
        {
            M(a, b
                , c);
            return null;
        }

        public unsafe object X52()
        {
            M(a,
              b, //~ WrongIndentSize
              c);
            return null;
        }

        public unsafe object X53()
        {
            M(a,
                b
            , c); //~ BadIndent
            return null;
        }

        public unsafe object X54()
        {
            unchecked
            {
                a++;
            }
            return null;
        }

        public unsafe object X55()
        {
            fixed (int* p = &a)
            fixed (int* q = &b)
            {
                a++;
            }
            return null;
        }

        public unsafe object X56()
        {
            do
            {
                a++;
            }
            while (a == 1);
            return null;
        }

        public unsafe object X57()
        {
            var x = (from i in l
                where i == 1
                select i).ToList();
            return null;
        }

        public unsafe object X58()
        {
            var x = (from i in l
                     where i == 1 //~ WrongIndentSize
                     select i).ToList();
            return null;
        }

        public unsafe object X59()
        {
            Action x = delegate
            {
                a++;
            };
            return null;
        }

        public unsafe object X60()
        {
            x.M(async () =>
            {
                a++;
            });
            return null;
        }

        public unsafe object X61()
        {
            x
                .M(async () =>
                {
                    a++;
                })
                .M(a);
            return null;
        }

        public unsafe object X62()
        {
            x.M(async () =>
                {
                    a++;
                })
                .M(a);
            return null;
        }

        public unsafe object X63()
        {
            x.M(a)
             .M(b); //~ WrongIndentSize
            return null;
        }

        public unsafe object X64()
        {
            throw a == 1
                ? new A()
                : new B();
            return null;
        }

        public unsafe object X65()
        {
            var x = a
                    ?? b
                    ?? c;
            return null;
        }

        public unsafe object X66()
        {
            var x = a
                ?? b; //~ WrongIndentSize
            return null;
        }

        public unsafe object X67()
        {
            x = a
                ?? b;
            return null;
        }

        public unsafe object X68()
        {
            return a
                ?? b; //~ WrongIndentSize
            return null;
        }

        public unsafe object X69()
        {
            return a
                   ?? b;
            return null;
        }

        public unsafe object X70()
        {
            return a &&
                b; //~ WrongIndentSize
            return null;
        }

        public unsafe object X71()
        {
            var x = a is
            {
                B: 1
            };
            return null;
        }

        public unsafe object X72()
        {
            if (a is { B: 1 }
                and { C: 2 })
            {
                a++;
            }
            return null;
        }

        public void Y66(int a)
    { //~ BadDeclarationBracesIndent
            F1 = a; //~ WrongIndentSize
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        } //~ BadControlBracesIndent

        public void Y68(int a)
          { //~ BadDeclarationBracesIndent
            F1 = a; //~ WrongIndentSize
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        } //~ BadControlBracesIndent

        public void Y71(int a)
        {
        F1 = a; //~ BadDeclarationBracesIndent
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y73(int a)
        {
              F1 = a; //~ WrongIndentSize
            // c //~ BadIndent
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y76(int a)
        {
            F1 = a;
        // c //~ BadIndent
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y78(int a)
        {
            F1 = a;
              // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y81(int a)
        {
            F1 = a;
            // c
        F2 = a; //~ BadIndent
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y83(int a)
        {
            F1 = a;
            // c
              F2 = a; //~ BadIndent
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y86(int a)
        {
            F1 = a;
            // c
            F2 = a;
        if (a > 1) //~ BadIndent
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y88(int a)
        {
            F1 = a;
            // c
            F2 = a;
              if (a > 1) //~ BadIndent
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y91(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
            F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y93(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                  F1 = 2; //~ WrongIndentSize
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y96(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
        var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y98(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
              var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y101(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
        { //~ BadExpressionBracesIndent
                1, //~ WrongIndentSize
                2
            }; //~ BadExpressionBracesIndent
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y103(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
              { //~ BadExpressionBracesIndent
                1, //~ WrongIndentSize
                2
            }; //~ BadExpressionBracesIndent
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y106(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
            1, //~ BadExpressionBracesIndent
                2 //~ BadIndent
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y108(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                  1, //~ WrongIndentSize
                2 //~ BadIndent
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y111(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
            2 //~ BadIndent
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y113(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                  2 //~ BadIndent
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y116(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
        }; //~ BadExpressionBracesIndent
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y118(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
              }; //~ BadExpressionBracesIndent
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y121(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
        l //~ BadExpressionBracesIndent
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y123(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
              l //~ BadExpressionBracesIndent
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y126(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
            .Where(i => i == 1) //~ MissingIndent
                .ToList(); //~ BadIndent
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y128(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                  .Where(i => i == 1) //~ WrongIndentSize
                .ToList(); //~ BadIndent
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y131(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
            .ToList(); //~ BadIndent
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y133(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                  .ToList(); //~ BadIndent
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y136(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
        l.ForEach(i => //~ MissingIndent
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y138(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
              l.ForEach(i => //~ MissingIndent
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y141(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
        { //~ BadExpressionBracesIndent
                F1 = i; //~ WrongIndentSize
            }); //~ BadExpressionBracesIndent
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y143(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
              { //~ BadExpressionBracesIndent
                F1 = i; //~ WrongIndentSize
            }); //~ BadExpressionBracesIndent
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y146(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
            F1 = i; //~ BadExpressionBracesIndent
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y148(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                  F1 = i; //~ WrongIndentSize
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y151(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
        }); //~ BadExpressionBracesIndent
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y153(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
              }); //~ BadExpressionBracesIndent
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y156(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
        var c = a == 1 //~ BadExpressionBracesIndent
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y158(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
              var c = a == 1 //~ BadExpressionBracesIndent
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y161(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
            ? 1 //~ MissingIndent
                : 2; //~ BadIndent
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y163(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                  ? 1 //~ WrongIndentSize
                : 2; //~ BadIndent
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y166(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
            : 2; //~ BadIndent
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y168(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                  : 2; //~ BadIndent
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y171(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
        var x = a + //~ MissingIndent
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y173(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
              var x = a + //~ MissingIndent
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y176(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                c; //~ WrongIndentSize
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y178(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                      c; //~ WrongIndentSize
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y181(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
        M(a, //~ MissingIndent
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y183(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
              M(a, //~ MissingIndent
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y186(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
            x); //~ MissingIndent
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y188(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                  x); //~ WrongIndentSize
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y191(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
        M( //~ MissingIndent
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y193(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
              M( //~ MissingIndent
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y196(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
            a, //~ MissingIndent
                x //~ BadIndent
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y198(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                  a, //~ WrongIndentSize
                x //~ BadIndent
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y201(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
            x //~ BadIndent
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y203(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                  x //~ BadIndent
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y206(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
        ); //~ MissingIndent
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y208(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
              ); //~ MissingIndent
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y211(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
        if (a == 1 && //~ BadIndent
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y213(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
              if (a == 1 && //~ BadIndent
                c == 2)
            {
                F1 = 1;
            }
        }

        public void Y216(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
            c == 2) //~ MissingIndent
            {
                F1 = 1;
            }
        }

        public void Y218(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                  c == 2) //~ WrongIndentSize
            {
                F1 = 1;
            }
        }

        public void Y221(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
        { //~ WrongIndentSize
                F1 = 1; //~ WrongIndentSize
            } //~ BadControlBracesIndent
        }

        public void Y223(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
              { //~ WrongIndentSize
                F1 = 1; //~ WrongIndentSize
            } //~ BadControlBracesIndent
        }

        public void Y226(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
            F1 = 1; //~ BadControlBracesIndent
            }
        }

        public void Y228(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                  F1 = 1; //~ WrongIndentSize
            }
        }

        public void Y231(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
        } //~ BadControlBracesIndent
        }

        public void Y233(int a)
        {
            F1 = a;
            // c
            F2 = a;
            if (a > 1)
                F1 = 2;
            var l = new List<int>
            {
                1,
                2
            };
            l
                .Where(i => i == 1)
                .ToList();
            l.ForEach(i =>
            {
                F1 = i;
            });
            var c = a == 1
                ? 1
                : 2;
            var x = a +
                    c;
            M(a,
                x);
            M(
                a,
                x
            );
            if (a == 1 &&
                c == 2)
            {
                F1 = 1;
              } //~ BadControlBracesIndent
        }
    }
}
