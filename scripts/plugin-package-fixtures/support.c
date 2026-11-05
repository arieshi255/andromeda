/* Controlled native package fixture: never shipped or loaded in a game. */
__declspec(dllexport) unsigned package_fixture_value(void)
{
    return 42;
}
